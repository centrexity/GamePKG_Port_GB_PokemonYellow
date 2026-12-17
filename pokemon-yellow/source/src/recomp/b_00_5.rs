// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x00 (part 5).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_00_24a8(g: &mut Gb) {
    loop {
        match g.pc {
            0x24A8 => {
                g.tick(16); g.push16(0x24AB); g.pc = 0x2566; return;
            }
            0x24AB => {
                g.tick(4); let v_t = g.e; g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x24B6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x24B0;
                if g.should_yield() { return; }
                continue;
            }
            0x24B0 => {
                g.tick(8);
                let v_r = g.cb_sla(g.e); g.e = v_r;
                g.tick(8);
                let v_r = g.cb_rl(g.d); g.d = v_r;
                g.tick(12);
                g.pc = 0x24A8;
                if g.should_yield() { return; }
                continue;
            }
            0x24B6 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.pc = 0x24BA;
                if g.should_yield() { return; }
            }
            0x24BA => {
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x24BF); g.pc = 0x253F; return;
            }
            0x24BF => {
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(16); g.push16(0x24C3); g.pc = 0x24CE; return;
            }
            0x24C3 => {
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x24CA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x24C8;
                if g.should_yield() { return; }
                continue;
            }
            0x24C8 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.pc = 0x24CA;
                if g.should_yield() { return; }
            }
            0x24CA => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x24BA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x24CC;
                if g.should_yield() { return; }
                continue;
            }
            0x24CC => {
                g.tick(12);
                g.pc = 0x2476;
                return;
            }
            0x24CE => {
                g.tick(12); g.a = g.read8(0xD0A3);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD0A1);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x24EC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x24D9;
                if g.should_yield() { return; }
                continue;
            }
            0x24D9 => {
                g.tick(12); g.write8(0xD0A1, g.a);
                g.tick(12); g.a = g.read8(0xD0AC);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD0AC, g.a);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x24E4;
                if g.should_yield() { return; }
                continue;
            }
            0x24E4 => {
                g.tick(12); g.a = g.read8(0xD0AD);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD0AD, g.a);
                g.pc = 0x24EB;
                if g.should_yield() { return; }
            }
            0x24EA => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x24EB;
                if g.should_yield() { return; }
                continue;
            }
            0x24EB => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x24EC => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD0A1, g.a);
                g.tick(12); g.a = g.read8(0xD0A6);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2506;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x24F6;
                if g.should_yield() { return; }
                continue;
            }
            0x24F6 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD0A6, g.a);
                g.tick(12); g.set_hl(0xD0AE);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD0AC, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD0AD, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2506 => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD0A6, g.a);
                g.tick(12); g.a = g.read8(0xD0A0);
                g.tick(8); g.alu_add(0x08);
                g.tick(12); g.write8(0xD0A0, g.a);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD0A2);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2526;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x251A;
                if g.should_yield() { return; }
                continue;
            }
            0x251A => {
                g.tick(12); g.a = g.read8(0xD0AC);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD0AD);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(16);
                g.pc = 0x278D;
                return;
            }
            0x2526 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD0A0, g.a);
                g.tick(12); g.a = g.read8(0xD0A7);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x253C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2532;
                if g.should_yield() { return; }
                continue;
            }
            0x2532 => {
                g.tick(8); g.alu_xor(0x01);
                g.tick(8);
                g.a = g.a | 0x02;
                g.tick(12); g.write8(0xD0A7, g.a);
                g.tick(16);
                g.pc = 0x244C;
                return;
            }
            0x253C => {
                g.tick(16);
                g.pc = 0x25B5;
                if g.should_yield() { return; }
                continue;
            }
            0x253F => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xD0A6);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x255A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2546;
                if g.should_yield() { return; }
                continue;
            }
            0x2546 => {
                g.tick(8); g.alu_cp(0x02);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x2552;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x254A;
                if g.should_yield() { return; }
                continue;
            }
            0x254A => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2558;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x254C;
                if g.should_yield() { return; }
                continue;
            }
            0x254C => {
                g.tick(8);
                let v_r = g.cb_rrc(g.e); g.e = v_r;
                g.tick(8);
                let v_r = g.cb_rrc(g.e); g.e = v_r;
                g.tick(12);
                g.pc = 0x255A;
                if g.should_yield() { return; }
                continue;
            }
            0x2552 => {
                g.tick(8);
                let v_r = g.cb_sla(g.e); g.e = v_r;
                g.tick(8);
                let v_r = g.cb_sla(g.e); g.e = v_r;
                g.tick(12);
                g.pc = 0x255A;
                if g.should_yield() { return; }
                continue;
            }
            0x2558 => {
                g.tick(8);
                let v_r = g.cb_swap(g.e); g.e = v_r;
                g.pc = 0x255A;
                if g.should_yield() { return; }
            }
            0x255A => {
                g.tick(12); g.a = g.read8(0xD0AC);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD0AD);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.e; g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2566 => {
                g.tick(12); g.a = g.read8(0xD0A5);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2574;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x256C;
                if g.should_yield() { return; }
                continue;
            }
            0x256C => {
                g.tick(16); g.push16(0x256F); g.pc = 0x2581; return;
            }
            0x256F => {
                g.tick(12); g.write8(0xD0A4, g.a);
                g.tick(8); g.a = 0x08;
                g.pc = 0x2574;
                if g.should_yield() { return; }
            }
            0x2574 => {
                g.tick(12); g.write8(0xD0A5, g.a);
                g.tick(12); g.a = g.read8(0xD0A4);
                g.tick(4); g.op_rlca();
                g.tick(12); g.write8(0xD0A4, g.a);
                g.tick(8); g.alu_and(0x01);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2581 => {
                g.tick(12); g.a = g.read8(0xD0AA);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD0AB);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xD0AA, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xD0AB, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x25B5 => {
                g.tick(12); g.a = g.read8(0xD0A8);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x276D;
                    return;
                }
                g.tick(12);
                g.pc = 0x25BD;
                if g.should_yield() { return; }
                continue;
            }
            0x25BD => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x26BD;
                    return;
                }
                g.tick(12);
                g.pc = 0x25C1;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_25c1(g: &mut Gb) {
    loop {
        match g.pc {
            0x25C1 => {
                g.tick(12); g.set_hl(0xA188);
                g.tick(16); g.push16(0x25C7); g.pc = 0x25CA; return;
            }
            0x25C7 => {
                g.tick(12); g.set_hl(0xA310);
                g.pc = 0x25CA;
                if g.should_yield() { return; }
            }
            0x25CA => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD0A0, g.a);
                g.tick(12); g.write8(0xD0A1, g.a);
                g.tick(16); g.push16(0x25D4); g.pc = 0x278D; return;
            }
            0x25D4 => {
                g.tick(12); g.a = g.read8(0xD0A9);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x25E2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x25DA;
                if g.should_yield() { return; }
                continue;
            }
            0x25DA => {
                g.tick(12); g.set_hl(0x26AD);
                g.tick(12); g.set_de(0x26B5);
                g.tick(12);
                g.pc = 0x25E8;
                if g.should_yield() { return; }
                continue;
            }
            0x25E2 => {
                g.tick(12); g.set_hl(0x269D);
                g.tick(12); g.set_de(0x26A5);
                g.pc = 0x25E8;
                if g.should_yield() { return; }
            }
            0x25E8 => {
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xD0B0, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xD0B1, g.a);
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(12); g.write8(0xD0B2, g.a);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(12); g.write8(0xD0B3, g.a);
                g.tick(8); g.e = 0x00;
                g.pc = 0x25FA;
                if g.should_yield() { return; }
            }
            0x25FA => {
                g.tick(12); g.a = g.read8(0xD0AC);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD0AD);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x0F);
                g.tick(16); g.push16(0x260B); g.pc = 0x2663; return;
            }
            0x260B => {
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_and(0x0F);
                g.tick(16); g.push16(0x2614); g.pc = 0x2663; return;
            }
            0x2614 => {
                g.tick(4); let v_t = g.d; g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD0AC);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD0AD);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD0A3);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x2627;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2626;
                if g.should_yield() { return; }
                continue;
            }
            0x2626 => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.pc = 0x2627;
                if g.should_yield() { return; }
            }
            0x2627 => {
                g.tick(12); g.write8(0xD0AC, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xD0AD, g.a);
                g.tick(12); g.a = g.read8(0xD0A0);
                g.tick(8); g.alu_add(0x08);
                g.tick(12); g.write8(0xD0A0, g.a);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD0A2);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x25FA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x263D;
                if g.should_yield() { return; }
                continue;
            }
            0x263D => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.write8(0xD0A0, g.a);
                g.tick(12); g.a = g.read8(0xD0A1);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD0A1, g.a);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD0A3);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x265E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2650;
                if g.should_yield() { return; }
                continue;
            }
            0x2650 => {
                g.tick(12); g.a = g.read8(0xD0AE);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD0AF);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(16); g.push16(0x265C); g.pc = 0x278D; return;
            }
            0x265C => {
                g.tick(12);
                g.pc = 0x25FA;
                if g.should_yield() { return; }
                continue;
            }
            0x265E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD0A1, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2663 => {
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8); g.c = 0x00;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x266B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2669;
                if g.should_yield() { return; }
                continue;
            }
            0x2669 => {
                g.tick(8); g.c = 0x01;
                g.pc = 0x266B;
                if g.should_yield() { return; }
            }
            0x266B => {
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD0A9);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2676;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2672;
                if g.should_yield() { return; }
                continue;
            }
            0x2672 => {
                g.tick(8);
                let v_t = g.e; g.cb_bit(3, v_t);
                g.tick(12);
                g.pc = 0x2678;
                if g.should_yield() { return; }
                continue;
            }
            0x2676 => {
                g.tick(8);
                let v_t = g.e; g.cb_bit(0, v_t);
                g.pc = 0x2678;
                if g.should_yield() { return; }
            }
            0x2678 => {
                g.tick(4); let v_t = g.l; g.e = v_t;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2684;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x267B;
                if g.should_yield() { return; }
                continue;
            }
            0x267B => {
                g.tick(12); g.a = g.read8(0xD0B0);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD0B1);
                g.tick(12);
                g.pc = 0x268B;
                if g.should_yield() { return; }
                continue;
            }
            0x2684 => {
                g.tick(12); g.a = g.read8(0xD0B2);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD0B3);
                g.pc = 0x268B;
                if g.should_yield() { return; }
            }
            0x268B => {
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x2692;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2691;
                if g.should_yield() { return; }
                continue;
            }
            0x2691 => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.pc = 0x2692;
                if g.should_yield() { return; }
            }
            0x2692 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8);
                let v_t = g.c; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2699;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2697;
                if g.should_yield() { return; }
                continue;
            }
            0x2697 => {
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.pc = 0x2699;
                if g.should_yield() { return; }
            }
            0x2699 => {
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x26BD => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD0A0, g.a);
                g.tick(12); g.write8(0xD0A1, g.a);
                g.tick(16); g.push16(0x26C7); g.pc = 0x2737; return;
            }
            0x26C7 => {
                g.tick(12); g.a = g.read8(0xD0AC);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD0AD);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(16); g.push16(0x26D2); g.pc = 0x25CA; return;
            }
            0x26D2 => {
                g.tick(16); g.push16(0x26D5); g.pc = 0x2737; return;
            }
            0x26D5 => {
                g.tick(12); g.a = g.read8(0xD0AC);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD0AD);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(12); g.a = g.read8(0xD0AE);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xD0AF);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.pc = 0x26E5;
                if g.should_yield() { return; }
            }
            0x26E5 => {
                g.tick(12); g.a = g.read8(0xD0A9);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2701;
                    return;
                }
                g.tick(8);
                g.pc = 0x26EB;
                if g.should_yield() { return; }
                continue;
            }
            0x26EA => {
                g.tick(8); g.d = 0xD5;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x0F);
                g.tick(16); g.push16(0x26F5); g.pc = 0x272D; return;
            }
            0x26EB => {
                g.tick(8); g.push16(g.de());
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x0F);
                g.tick(16); g.push16(0x26F5); g.pc = 0x272D; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_26f5(g: &mut Gb) {
    loop {
        match g.pc {
            0x26F5 => {
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_and(0x0F);
                g.tick(16); g.push16(0x26FE); g.pc = 0x272D; return;
            }
            0x26FE => {
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); g.write8(g.de(), g.a);
                g.pc = 0x2701;
                if g.should_yield() { return; }
            }
            0x2701 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.b; g.alu_xor(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD0A1);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD0A1, g.a);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD0A3);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x26E5;
                    return;
                }
                g.tick(8);
                g.pc = 0x2715;
                if g.should_yield() { return; }
                continue;
            }
            0x2715 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD0A1, g.a);
                g.tick(12); g.a = g.read8(0xD0A0);
                g.tick(8); g.alu_add(0x08);
                g.tick(12); g.write8(0xD0A0, g.a);
                g.pc = 0x2721;
                if g.should_yield() { return; }
            }
            0x2721 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD0A2);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x26E5;
                    return;
                }
                g.tick(8);
                g.pc = 0x2728;
                if g.should_yield() { return; }
                continue;
            }
            0x2728 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD0A0, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x272D => {
                g.tick(12); g.set_de(0x275D);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x2735;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2734;
                if g.should_yield() { return; }
                continue;
            }
            0x2734 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x2735;
                if g.should_yield() { return; }
            }
            0x2735 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2737 => {
                g.tick(12); g.a = g.read8(0xD0A7);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2746;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x273E;
                if g.should_yield() { return; }
                continue;
            }
            0x273E => {
                g.tick(12); g.set_de(0xA188);
                g.tick(12); g.set_hl(0xA310);
                g.tick(12);
                g.pc = 0x274C;
                if g.should_yield() { return; }
                continue;
            }
            0x2746 => {
                g.tick(12); g.set_de(0xA310);
                g.tick(12); g.set_hl(0xA188);
                g.pc = 0x274C;
                if g.should_yield() { return; }
            }
            0x274C => {
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xD0AC, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xD0AD, g.a);
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(12); g.write8(0xD0AE, g.a);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(12); g.write8(0xD0AF, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x276D => {
                g.tick(16); g.push16(0x2770); g.pc = 0x2737; return;
            }
            0x2770 => {
                g.tick(12); g.a = g.read8(0xD0A9);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x2775;
                if g.should_yield() { return; }
            }
            0x2775 => {
                g.tick(12); g.write8(0xD0A9, g.a);
                g.pc = 0x2778;
                if g.should_yield() { return; }
            }
            0x2777 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x2778;
                if g.should_yield() { return; }
                continue;
            }
            0x2778 => {
                g.tick(12); g.a = g.read8(0xD0AE);
                g.pc = 0x277B;
                if g.should_yield() { return; }
            }
            0x2779 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_xor(v_t);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x277B;
                if g.should_yield() { return; }
                continue;
            }
            0x277B => {
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD0AF);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(16); g.push16(0x2783); g.pc = 0x25CA; return;
            }
            0x2783 => {
                g.tick(16); g.push16(0x2786); g.pc = 0x2737; return;
            }
            0x2786 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xD0A9, g.a);
                g.tick(16);
                g.pc = 0x26BD;
                return;
            }
            0x278D => {
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xD0AC, g.a);
                g.tick(12); g.write8(0xD0AE, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xD0AD, g.a);
                g.tick(12); g.write8(0xD0AF, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x279C => {
                g.tick(12); g.set_hl(0xC100);
                g.tick(16); g.push16(0x27A2); g.pc = 0x27BA; return;
            }
            0x27A2 => {
                g.tick(12); g.set_hl(0xC200);
                g.tick(16); g.push16(0x27A8); g.pc = 0x27BA; return;
            }
            0x27A8 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xC100, g.a);
                g.tick(12); g.write8(0xC20E, g.a);
                g.tick(12); g.set_hl(0xC104);
                g.tick(8); g.write8(g.hl(), 0x3C);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x40);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x27BA => {
                g.tick(12); g.set_bc(0x0010);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x27C1); g.pc = 0x166E; return;
            }
            0x27C1 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x27C2 => {
                g.tick(12); g.a = g.read8(0xCFC6);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x27D3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x27C8;
                if g.should_yield() { return; }
                continue;
            }
            0x27C8 => {
                g.tick(12); g.a = g.read8(0xD72B);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                g.pc = 0x27CD;
                if g.should_yield() { return; }
            }
            0x27CD => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x27CE;
                if g.should_yield() { return; }
                continue;
            }
            0x27CE => {
                g.tick(8); g.a = 0x77;
                g.tick(8); g.write8(0xFF24, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x27D3 => {
                g.tick(12); g.a = g.read8(0xCFC8);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x27DE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x27D9;
                if g.should_yield() { return; }
                continue;
            }
            0x27D9 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCFC8, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x27DE => {
                g.tick(12); g.a = g.read8(0xCFC7);
                g.tick(12); g.write8(0xCFC8, g.a);
                g.tick(8); g.a = g.read8(0xFF24);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x27FA;
                    return;
                }
                g.tick(8);
                g.pc = 0x27E9;
                if g.should_yield() { return; }
                continue;
            }
            0x27E9 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_and(0xF0);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(8); g.write8(0xFF24, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_27fa(g: &mut Gb) {
    loop {
        match g.pc {
            0x27FA => {
                g.tick(12); g.a = g.read8(0xCFC6);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCFC6, g.a);
                g.tick(16); g.push16(0x2805); g.pc = 0x2233; return;
            }
            0x2805 => {
                g.tick(12); g.a = g.read8(0xC0F0);
                g.tick(12); g.write8(0xC0EF, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xC0EE, g.a);
                g.tick(16);
                g.pc = 0x2238;
                return;
            }
            0x2817 => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.b = 0x01;
                g.tick(12); g.set_hl(0x6F0E);
                g.tick(16); g.push16(0x2822); g.pc = 0x3E84; return;
            }
            0x2822 => {
                g.tick(12); g.set_hl(0xCF11);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(0, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFE; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2831;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x282B;
                if g.should_yield() { return; }
                continue;
            }
            0x282B => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(16); g.push16(0x2831); g.pc = 0x0F8B; return;
            }
            0x2831 => {
                g.tick(8); g.a = 0x1E;
                g.tick(8); g.write8(0xFFD5, g.a);
                g.tick(12); g.set_hl(0xD36B);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(12); g.write8(0xCF13, g.a);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.pc = 0x2843;
                if g.should_yield() { return; }
            }
            0x2843 => {
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x29D1;
                    return;
                }
                g.tick(12);
                g.pc = 0x2846;
                if g.should_yield() { return; }
                continue;
            }
            0x2846 => {
                g.tick(8); g.alu_cp(0xD4);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x29C6;
                    return;
                }
                g.tick(12);
                g.pc = 0x284B;
                if g.should_yield() { return; }
                continue;
            }
            0x284B => {
                g.tick(8); g.alu_cp(0xD3);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x296F;
                    return;
                }
                g.tick(12);
                g.pc = 0x2850;
                if g.should_yield() { return; }
                continue;
            }
            0x284F => {
                g.tick(8); g.alu_add_hl(g.hl());
                g.pc = 0x2850;
                if g.should_yield() { return; }
            }
            0x2850 => {
                g.tick(8); g.alu_cp(0xD0);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x297A;
                    return;
                }
                g.tick(12);
                g.pc = 0x2855;
                if g.should_yield() { return; }
                continue;
            }
            0x2855 => {
                g.tick(8); g.alu_cp(0xD1);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x2988;
                    return;
                }
                g.tick(12);
                g.pc = 0x285A;
                if g.should_yield() { return; }
                continue;
            }
            0x285A => {
                g.tick(8); g.alu_cp(0xD2);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x29B8;
                    return;
                }
                g.tick(12);
                g.pc = 0x285F;
                if g.should_yield() { return; }
                continue;
            }
            0x285F => {
                g.tick(12); g.a = g.read8(0xD4E0);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(4); let v_t = g.e; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x286A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2868;
                if g.should_yield() { return; }
                continue;
            }
            0x2868 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x2879;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x286A;
                if g.should_yield() { return; }
                continue;
            }
            0x286A => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD4E3);
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x2879;
                if g.should_yield() { return; }
            }
            0x2879 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xFE);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x2915;
                    return;
                }
                g.tick(12);
                g.pc = 0x2888;
                if g.should_yield() { return; }
                continue;
            }
            0x2888 => {
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x2955;
                    return;
                }
                g.tick(12);
                g.pc = 0x288D;
                if g.should_yield() { return; }
                continue;
            }
            0x288D => {
                g.tick(8); g.alu_cp(0xFC);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x33EF;
                    return;
                }
                g.tick(12);
                g.pc = 0x2892;
                if g.should_yield() { return; }
                continue;
            }
            0x2892 => {
                g.tick(8); g.alu_cp(0xFD);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x33F9;
                    return;
                }
                g.tick(12);
                g.pc = 0x2897;
                if g.should_yield() { return; }
                continue;
            }
            0x2897 => {
                g.tick(8); g.alu_cp(0xF9);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x340E;
                    return;
                }
                g.tick(12);
                g.pc = 0x289C;
                if g.should_yield() { return; }
                continue;
            }
            0x289C => {
                g.tick(8); g.alu_cp(0xF5);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x28AA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x28A0;
                if g.should_yield() { return; }
                continue;
            }
            0x28A0 => {
                g.tick(8); g.b = 0x1D;
                g.tick(12); g.set_hl(0x4726);
                g.tick(16); g.push16(0x28A8); g.pc = 0x3E84; return;
            }
            0x28A7 => {
                g.tick(8); g.a = 0x18;
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.pc = 0x28AA;
                if g.should_yield() { return; }
            }
            0x28A8 => {
                g.tick(12);
                g.pc = 0x28C6;
                if g.should_yield() { return; }
                continue;
            }
            0x28AA => {
                g.tick(8); g.alu_cp(0xF7);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x3403;
                    return;
                }
                g.tick(12);
                g.pc = 0x28AF;
                if g.should_yield() { return; }
                continue;
            }
            0x28AF => {
                g.tick(8); g.alu_cp(0xF6);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x28BD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x28B3;
                if g.should_yield() { return; }
                continue;
            }
            0x28B3 => {
                g.tick(12); g.set_hl(0x7035);
                g.tick(8); g.b = 0x01;
                g.tick(16); g.push16(0x28BB); g.pc = 0x3E84; return;
            }
            0x28BB => {
                g.tick(12);
                g.pc = 0x28C6;
                if g.should_yield() { return; }
                continue;
            }
            0x28BD => {
                g.tick(16); g.push16(0x28C0); g.pc = 0x3C46; return;
            }
            0x28C0 => {
                g.tick(12); g.a = g.read8(0xCC3C);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x28CF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x28C6;
                if g.should_yield() { return; }
                continue;
            }
            0x28C6 => {
                g.tick(12); g.a = g.read8(0xCC47);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x28CF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x28CC;
                if g.should_yield() { return; }
                continue;
            }
            0x28CC => {
                g.tick(16); g.push16(0x28CF); g.pc = 0x3852; return;
            }
            0x28CF => {
                g.tick(16); g.push16(0x28D2); g.pc = 0x01B9; return;
            }
            0x28D2 => {
                g.tick(8); g.a = g.read8(0xFFB4);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x28CF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x28D8;
                if g.should_yield() { return; }
                continue;
            }
            0x28D8 => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(16); g.push16(0x28DE); g.pc = 0x0F8B; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_28de(g: &mut Gb) {
    loop {
        match g.pc {
            0x28DE => {
                g.tick(8); g.a = 0x90;
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(16); g.push16(0x28E5); g.pc = 0x1E64; return;
            }
            0x28E5 => {
                g.tick(16); g.push16(0x28E8); g.pc = 0x1E6F; return;
            }
            0x28E8 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.set_hl(0xC219);
                g.tick(8); g.c = 0x0F;
                g.tick(12); g.set_de(0x0010);
                g.pc = 0x28F3;
                if g.should_yield() { return; }
            }
            0x28EA => {
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                g.tick(12); g.set_hl(0xC219);
                g.tick(8); g.c = 0x0F;
                g.tick(12); g.set_de(0x0010);
                g.pc = 0x28F3;
                if g.should_yield() { return; }
            }
            0x28F3 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.h); g.h = v_r;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x28F3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x28FB;
                if g.should_yield() { return; }
                continue;
            }
            0x28FB => {
                g.tick(16); g.push16(0x28FE); g.pc = 0x3DBA; return;
            }
            0x28FE => {
                g.tick(12); g.set_hl(0xCFC3);
                g.pc = 0x2901;
                if g.should_yield() { return; }
            }
            0x2901 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFE; g.write8(g.hl(), v_t);
                g.pc = 0x2903;
                if g.should_yield() { return; }
            }
            0x2903 => {
                g.tick(12); g.a = g.read8(0xD731);
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                if g.flag_z() {
                    g.tick(16); g.push16(0x290B); g.pc = 0x07D7; return;
                }
                g.tick(12);
                g.pc = 0x290B;
                if g.should_yield() { return; }
                continue;
            }
            0x290B => {
                g.tick(16); g.push16(0x290E); g.pc = 0x0B06; return;
            }
            0x290E => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x2912); g.pc = 0x3E7E; return;
            }
            0x2912 => {
                g.tick(16);
                g.pc = 0x231C;
                return;
            }
            0x2915 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0x2938);
                g.tick(16); g.push16(0x291C); g.pc = 0x3C36; return;
            }
            0x291C => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(16); g.push16(0x2921); g.pc = 0x293D; return;
            }
            0x2921 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCF93, g.a);
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x292E); g.pc = 0x3E7E; return;
            }
            0x292E => {
                g.tick(16); g.push16(0x2931); g.pc = 0x69A5; return;
            }
            0x2931 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x2935); g.pc = 0x3E7E; return;
            }
            0x2935 => {
                g.tick(16);
                g.pc = 0x28C6;
                return;
            }
            0x293D => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xD127, g.a);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xD128, g.a);
                g.tick(12); g.set_de(0xCF7A);
                g.pc = 0x294D;
                if g.should_yield() { return; }
            }
            0x294D => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x294D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2954;
                if g.should_yield() { return; }
                continue;
            }
            0x2954 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2955 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x2965); g.pc = 0x3E7E; return;
            }
            0x2965 => {
                g.tick(16); g.push16(0x2968); g.pc = 0x6D97; return;
            }
            0x2968 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x296C); g.pc = 0x3E7E; return;
            }
            0x296C => {
                g.tick(16);
                g.pc = 0x28C6;
                return;
            }
            0x296F => {
                g.tick(12); g.set_hl(0x6385);
                g.tick(8); g.b = 0x07;
                g.tick(16); g.push16(0x2977); g.pc = 0x3E84; return;
            }
            0x2977 => {
                g.tick(16);
                g.pc = 0x28C6;
                return;
            }
            0x297A => {
                g.tick(12); g.set_hl(0x2983);
                g.tick(16); g.push16(0x2980); g.pc = 0x3C36; return;
            }
            0x2980 => {
                g.tick(16);
                g.pc = 0x28C6;
                return;
            }
            0x2988 => {
                g.tick(12); g.set_hl(0x29B3);
                g.tick(16); g.push16(0x298E); g.pc = 0x3C36; return;
            }
            0x298E => {
                g.tick(12); g.a = g.read8(0xD731);
                g.tick(8);
                g.a = g.a & 0xDF;
                g.tick(12); g.write8(0xD731, g.a);
                g.tick(12); g.a = g.read8(0xD78F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x29B0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x299D;
                if g.should_yield() { return; }
                continue;
            }
            0x299D => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xDA46, g.a);
                g.tick(12); g.write8(0xD70C, g.a);
                g.tick(12); g.write8(0xD70D, g.a);
                g.tick(12); g.write8(0xD78F, g.a);
                g.tick(12); g.write8(0xCF0D, g.a);
                g.tick(12); g.write8(0xD61E, g.a);
                g.pc = 0x29B0;
                if g.should_yield() { return; }
            }
            0x29B0 => {
                g.tick(16);
                g.pc = 0x28CF;
                return;
            }
            0x29B8 => {
                g.tick(12); g.set_hl(0x29C1);
                g.tick(16); g.push16(0x29BE); g.pc = 0x3C36; return;
            }
            0x29BE => {
                g.tick(16);
                g.pc = 0x28C6;
                return;
            }
            0x29C6 => {
                g.tick(12); g.set_hl(0x5004);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x29CE); g.pc = 0x3E84; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_29ce(g: &mut Gb) {
    loop {
        match g.pc {
            0x29CE => {
                g.tick(16);
                g.pc = 0x28D8;
                return;
            }
            0x29D1 => {
                g.tick(8); g.a = 0x04;
                g.tick(16); g.push16(0x29D6); g.pc = 0x3E7E; return;
            }
            0x29D6 => {
                g.tick(12); g.a = g.read8(0xD6FF);
                g.tick(12); g.write8(0xD119, g.a);
                g.tick(8); g.a = 0x8F;
                g.tick(16); g.push16(0x29E1); g.pc = 0x2238; return;
            }
            0x29E1 => {
                g.tick(8); g.b = 0x01;
                g.tick(12); g.set_hl(0x6F80);
                g.tick(16); g.push16(0x29E9); g.pc = 0x3E84; return;
            }
            0x29E9 => {
                g.tick(8); g.b = 0x03;
                g.tick(12); g.set_hl(0x427B);
                g.tick(16); g.push16(0x29F1); g.pc = 0x3E84; return;
            }
            0x29F1 => {
                g.tick(16); g.push16(0x29F4); g.pc = 0x231C; return;
            }
            0x29F4 => {
                g.tick(16); g.push16(0x29F7); g.pc = 0x3AAB; return;
            }
            0x29F7 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2A1A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x29FC;
                if g.should_yield() { return; }
                continue;
            }
            0x29FC => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x29F4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2A02;
                if g.should_yield() { return; }
                continue;
            }
            0x2A01 => {
                g.tick(4); g.a = g.read8(0xFF00 | (g.c as u16));
                g.pc = 0x2A02;
                if g.should_yield() { return; }
            }
            0x2A02 => {
                g.tick(12); g.a = g.read8(0xCC2A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x29F4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2A08;
                if g.should_yield() { return; }
                continue;
            }
            0x2A08 => {
                g.tick(12); g.a = g.read8(0xD74A);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                g.tick(8); g.a = 0x06;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2A12;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2A11;
                if g.should_yield() { return; }
                continue;
            }
            0x2A11 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.pc = 0x2A12;
                if g.should_yield() { return; }
            }
            0x2A12 => {
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(16); g.push16(0x2A18); g.pc = 0x3BE6; return;
            }
            0x2A18 => {
                g.tick(12);
                g.pc = 0x29F4;
                if g.should_yield() { return; }
                continue;
            }
            0x2A1A => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2A37;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2A1E;
                if g.should_yield() { return; }
                continue;
            }
            0x2A1E => {
                g.tick(12); g.a = g.read8(0xD74A);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(8); g.c = 0x07;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2A2B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2A2A;
                if g.should_yield() { return; }
                continue;
            }
            0x2A2A => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.pc = 0x2A2B;
                if g.should_yield() { return; }
            }
            0x2A2B => {
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x29F4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2A2E;
                if g.should_yield() { return; }
                continue;
            }
            0x2A2E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(16); g.push16(0x2A35); g.pc = 0x3BE6; return;
            }
            0x2A35 => {
                g.tick(12);
                g.pc = 0x29F4;
                if g.should_yield() { return; }
                continue;
            }
            0x2A37 => {
                g.tick(16); g.push16(0x2A3A); g.pc = 0x3BD9; return;
            }
            0x2A3A => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(12); g.write8(0xCC2D, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_and(0x0A);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x2A72;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x2A46;
                if g.should_yield() { return; }
                continue;
            }
            0x2A46 => {
                g.tick(16); g.push16(0x2A49); g.pc = 0x36EC; return;
            }
            0x2A49 => {
                g.tick(12); g.a = g.read8(0xD74A);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                g.tick(12); g.a = g.read8(0xCC26);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2A54;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2A53;
                if g.should_yield() { return; }
                continue;
            }
            0x2A53 => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.pc = 0x2A54;
                if g.should_yield() { return; }
            }
            0x2A54 => {
                g.tick(8); g.alu_cp(0x00);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5C22;
                    return;
                }
                g.tick(12);
                g.pc = 0x2A59;
                if g.should_yield() { return; }
                continue;
            }
            0x2A59 => {
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5C36;
                    return;
                }
                g.tick(12);
                g.pc = 0x2A5E;
                if g.should_yield() { return; }
                continue;
            }
            0x2A5E => {
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5EAD;
                    return;
                }
                g.tick(12);
                g.pc = 0x2A63;
                if g.should_yield() { return; }
                continue;
            }
            0x2A5F => {
                g.tick(4); g.write8(g.bc(), g.a);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x5EAD;
                    return;
                }
                g.tick(12);
                g.pc = 0x2A63;
                if g.should_yield() { return; }
                continue;
            }
            0x2A63 => {
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x600A;
                    return;
                }
                g.tick(12);
                g.pc = 0x2A68;
                if g.should_yield() { return; }
                continue;
            }
            0x2A68 => {
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x6195;
                    return;
                }
                g.tick(12);
                g.pc = 0x2A6D;
                if g.should_yield() { return; }
                continue;
            }
            0x2A6D => {
                g.tick(8); g.alu_cp(0x05);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x61A8;
                    return;
                }
                g.tick(12);
                g.pc = 0x2A72;
                if g.should_yield() { return; }
                continue;
            }
            0x2A72 => {
                g.tick(16); g.push16(0x2A75); g.pc = 0x01B9; return;
            }
            0x2A75 => {
                g.tick(8); g.a = g.read8(0xFFB3);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2A72;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2A7B;
                if g.should_yield() { return; }
                continue;
            }
            0x2A7B => {
                g.tick(16); g.push16(0x2A7E); g.pc = 0x36A3; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_2a7e(g: &mut Gb) {
    loop {
        match g.pc {
            0x2A7E => {
                g.tick(16);
                g.pc = 0x28D8;
                return;
            }
            0x2A81 => {
                g.tick(8); g.c = 0x00;
                g.pc = 0x2A83;
                if g.should_yield() { return; }
            }
            0x2A83 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x08;
                g.pc = 0x2A87;
                if g.should_yield() { return; }
            }
            0x2A87 => {
                g.tick(8);
                let v_r = g.cb_srl(g.e); g.e = v_r;
                g.tick(8); g.a = 0x00;
                g.tick(4); let v_t = g.c; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2A87;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2A90;
                if g.should_yield() { return; }
                continue;
            }
            0x2A90 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2A83;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2A93;
                if g.should_yield() { return; }
                continue;
            }
            0x2A93 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2A98 => {
                g.tick(8); g.b = 0x01;
                g.tick(12); g.set_hl(0x68A6);
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x2AA0 => {
                g.tick(12); g.set_de(0xD348);
                g.tick(12); g.set_hl(0xFFA1);
                g.tick(8); g.c = 0x03;
                g.tick(8); g.a = 0x0B;
                g.tick(16); g.push16(0x2AAD); g.pc = 0x3EB4; return;
            }
            0x2AAD => {
                g.tick(8); g.a = 0x13;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x2AB5); g.pc = 0x3010; return;
            }
            0x2AB5 => {
                g.tick(8); g.a = 0xB2;
                g.tick(16); g.push16(0x2ABA); g.pc = 0x3736; return;
            }
            0x2ABA => {
                g.tick(16);
                g.pc = 0x373E;
                return;
            }
            0x2ABD => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x3D;
                g.tick(16); g.push16(0x2AC5); g.pc = 0x3E7E; return;
            }
            0x2AC5 => {
                g.tick(16); g.push16(0x2AC8); g.pc = 0x5BE1; return;
            }
            0x2AC8 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.pc = 0x2AC9;
                if g.should_yield() { return; }
            }
            0x2AC9 => {
                g.tick(16); g.push16(0x2ACC); g.pc = 0x3E7E; return;
            }
            0x2ACC => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2ACD => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x3D;
                g.tick(16); g.push16(0x2AD6); g.pc = 0x3E7E; return;
            }
            0x2AD6 => {
                g.tick(16); g.push16(0x2AD9); g.pc = 0x5B71; return;
            }
            0x2AD9 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(16); g.push16(0x2ADE); g.pc = 0x3E7E; return;
            }
            0x2ADE => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x2AE0 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x2AE1;
                if g.should_yield() { return; }
            }
            0x2AE1 => {
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFB7, g.a);
                g.tick(12); g.a = g.read8(0xD059);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2AF1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2AED;
                if g.should_yield() { return; }
                continue;
            }
            0x2AED => {
                g.tick(8); g.a = 0x01;
                g.tick(12);
                g.pc = 0x2AF3;
                if g.should_yield() { return; }
                continue;
            }
            0x2AF1 => {
                g.tick(8); g.a = 0x0F;
                g.pc = 0x2AF3;
                if g.should_yield() { return; }
            }
            0x2AF3 => {
                g.tick(16); g.push16(0x2AF6); g.pc = 0x35D9; return;
            }
            0x2AF6 => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC35, g.a);
                g.tick(12); g.write8(0xD129, g.a);
                g.tick(12); g.a = g.read8(0xCF8A);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xCF8B);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD129, g.a);
                g.tick(8); g.a = 0x0D;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x2B16); g.pc = 0x3010; return;
            }
            0x2B16 => {
                g.tick(16); g.push16(0x2B19); g.pc = 0x231C; return;
            }
            0x2B19 => {
                g.tick(12); g.set_hl(0xC3CC);
                g.tick(12); g.set_de(0x090E);
                g.tick(12); g.a = g.read8(0xCF93);
                g.pc = 0x2B22;
                if g.should_yield() { return; }
            }
            0x2B21 => {
                g.tick(8); g.push16(0x2B22); g.pc = 0x0008; return;
            }
            0x2B22 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2B28;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2B25;
                if g.should_yield() { return; }
                continue;
            }
            0x2B25 => {
                g.tick(16); g.push16(0x2B28); g.pc = 0x231C; return;
            }
            0x2B28 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC37, g.a);
                g.tick(12); g.a = g.read8(0xD129);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x2B36;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2B34;
                if g.should_yield() { return; }
                continue;
            }
            0x2B34 => {
                g.tick(8); g.a = 0x02;
                g.pc = 0x2B36;
                if g.should_yield() { return; }
            }
            0x2B36 => {
                g.tick(12); g.write8(0xCC28, g.a);
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xCC24, g.a);
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xCC25, g.a);
                g.tick(8); g.a = 0x07;
                g.tick(12); g.write8(0xCC29, g.a);
                g.tick(8); g.c = 0x0A;
                g.tick(16); g.push16(0x2B4D); g.pc = 0x372F; return;
            }
            0x2B4D => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x2B53); g.pc = 0x2D52; return;
            }
            0x2B53 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x2B5A); g.pc = 0x3DDB; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_2b5a(g: &mut Gb) {
    loop {
        match g.pc {
            0x2B5A => {
                g.tick(12); g.a = g.read8(0xD059);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2B7B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2B60;
                if g.should_yield() { return; }
                continue;
            }
            0x2B60 => {
                g.tick(8); g.a = 0xED;
                g.tick(12); g.write8(0xC3F5, g.a);
                g.tick(8); g.c = 0x14;
                g.tick(16); g.push16(0x2B6A); g.pc = 0x372F; return;
            }
            0x2B6A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(12); g.set_hl(0xC3F5);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xCC30, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xCC31, g.a);
                g.tick(12);
                g.pc = 0x2B8B;
                if g.should_yield() { return; }
                continue;
            }
            0x2B7B => {
                g.tick(16); g.push16(0x2B7E); g.pc = 0x1E6F; return;
            }
            0x2B7E => {
                g.tick(16); g.push16(0x2B81); g.pc = 0x3AAB; return;
            }
            0x2B81 => {
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x2B85); g.pc = 0x3B6D; return;
            }
            0x2B85 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x2C27;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x2B8B;
                if g.should_yield() { return; }
                continue;
            }
            0x2B8B => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(16); g.push16(0x2B91); g.pc = 0x3BD9; return;
            }
            0x2B91 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD12D, g.a);
                g.tick(12); g.write8(0xD12C, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC37, g.a);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xCC36);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xD129);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x2D33;
                    return;
                }
                g.tick(12);
                g.pc = 0x2BAD;
                if g.should_yield() { return; }
                continue;
            }
            0x2BAD => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x2D33;
                    return;
                }
                g.tick(12);
                g.pc = 0x2BB2;
                if g.should_yield() { return; }
                continue;
            }
            0x2BB2 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xCF91, g.a);
                g.tick(12); g.a = g.read8(0xCF93);
                g.tick(8); g.alu_cp(0x03);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2BBF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2BBD;
                if g.should_yield() { return; }
                continue;
            }
            0x2BBD => {
                g.tick(8);
                let v_r = g.cb_sla(g.c); g.c = v_r;
                g.pc = 0x2BBF;
                if g.should_yield() { return; }
            }
            0x2BBF => {
                g.tick(12); g.a = g.read8(0xCF8A);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xCF8B);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(12); g.a = g.read8(0xCF93);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2BF6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2BD5;
                if g.should_yield() { return; }
                continue;
            }
            0x2BD5 => {
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x2BD9); g.pc = 0x37D2; return;
            }
            0x2BD9 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xCF93);
                g.tick(8); g.alu_cp(0x03);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2BE6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2BE1;
                if g.should_yield() { return; }
                continue;
            }
            0x2BE1 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCF96, g.a);
                g.pc = 0x2BE6;
                if g.should_yield() { return; }
            }
            0x2BE6 => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.pc = 0x2BEC;
                if g.should_yield() { return; }
            }
            0x2BEA => {
                g.tick(4); let v_t = g.h; g.alu_or(v_t);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x2BEC;
                if g.should_yield() { return; }
                continue;
            }
            0x2BEC => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD0B6, g.a);
                g.tick(16); g.push16(0x2BF4); g.pc = 0x3762; return;
            }
            0x2BF4 => {
                g.tick(12);
                g.pc = 0x2C0B;
                if g.should_yield() { return; }
                continue;
            }
            0x2BF6 => {
                g.tick(12); g.set_hl(0xD162);
                g.tick(12); g.a = g.read8(0xCF8A);
                g.tick(4); let v_t = g.l; g.alu_cp(v_t);
                g.tick(12); g.set_hl(0xD2B4);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2C05;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x2C02;
                if g.should_yield() { return; }
                continue;
            }
            0x2C02 => {
                g.tick(12); g.set_hl(0xDE05);
                g.pc = 0x2C05;
                if g.should_yield() { return; }
            }
            0x2C05 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(16); g.push16(0x2C0B); g.pc = 0x139A; return;
            }
            0x2C0B => {
                g.tick(12); g.set_de(0xCD6D);
                g.tick(16); g.push16(0x2C11); g.pc = 0x3813; return;
            }
            0x2C0C => {
                g.tick(4);
                g.tick(16); g.push16(0x2C10); g.pc = 0x13CD; return;
            }
            0x2C10 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x2C50;
                    return;
                }
                g.tick(8);
                g.pc = 0x2C12;
                if g.should_yield() { return; }
                continue;
            }
            0x2C11 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD12D, g.a);
                g.tick(12); g.a = g.read8(0xCC26);
                g.pc = 0x2C19;
                if g.should_yield() { return; }
            }
            0x2C12 => {
                g.tick(12); g.set_bc(0x2DEA);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(12); g.a = g.read8(0xCC26);
                g.pc = 0x2C19;
                if g.should_yield() { return; }
            }
            0x2C19 => {
                g.tick(12); g.write8(0xD12C, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x2C1D;
                if g.should_yield() { return; }
            }
            0x2C1D => {
                g.tick(8); g.write8(0xFFB7, g.a);
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x35E8;
                return;
            }
            0x2C27 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x2D33;
                    return;
                }
                g.tick(12);
                g.pc = 0x2C2C;
                if g.should_yield() { return; }
                continue;
            }
            0x2C2C => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x68C9;
                    return;
                }
                g.tick(12);
                g.pc = 0x2C31;
                if g.should_yield() { return; }
                continue;
            }
            0x2C31 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x2C32;
                if g.should_yield() { return; }
            }
            0x2C32 => {
                g.tick(8);
                let v_t = g.b; g.cb_bit(7, v_t);
                g.tick(12); g.set_hl(0xCC36);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x2C48;
                    return;
                }
                g.tick(8);
                g.pc = 0x2C39;
                if g.should_yield() { return; }
                continue;
            }
            0x2C39 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_add(0x03);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD129);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x2B4D;
                    return;
                }
                g.tick(12);
                g.pc = 0x2C44;
                if g.should_yield() { return; }
                continue;
            }
            0x2C44 => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(16);
                g.pc = 0x2B4D;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

