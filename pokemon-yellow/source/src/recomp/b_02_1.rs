// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x02 (part 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_02_5821(g: &mut Gb) {
    loop {
        match g.pc {
            0x5821 => {
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5826;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5825;
                if g.should_yield() { return; }
                continue;
            }
            0x5825 => {
                g.tick(8); g.alu_add_hl(g.de());
                g.pc = 0x5826;
                if g.should_yield() { return; }
            }
            0x5826 => {
                g.tick(8);
                let v_r = g.cb_sla(g.e); g.e = v_r;
                g.tick(8);
                let v_r = g.cb_rl(g.d); g.d = v_r;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x582F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x582D;
                if g.should_yield() { return; }
                continue;
            }
            0x582D => {
                g.tick(12);
                g.pc = 0x5821;
                if g.should_yield() { return; }
                continue;
            }
            0x582F => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5830 => {
                g.tick(8); g.h = 0x00;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(12); g.set_hl(0x59A5);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.pc = 0x583E;
                if g.should_yield() { return; }
            }
            0x583E => {
                g.tick(8); g.alu_cp(0x07);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5849;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5842;
                if g.should_yield() { return; }
                continue;
            }
            0x5842 => {
                g.tick(8);
                let v_r = g.cb_sra(g.d); g.d = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.e); g.e = v_r;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12);
                g.pc = 0x583E;
                if g.should_yield() { return; }
                continue;
            }
            0x5849 => {
                g.tick(8); g.a = 0x08;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x584E => {
                g.tick(12); g.write8(0xC001, g.a);
                g.tick(12); g.a = g.read8(0xC001);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x58CF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5859;
                if g.should_yield() { return; }
                continue;
            }
            0x5859 => {
                g.tick(8); g.alu_cp(0xB9);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x586E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x585E;
                if g.should_yield() { return; }
                continue;
            }
            0x585E => {
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x586E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5861;
                if g.should_yield() { return; }
                continue;
            }
            0x5861 => {
                g.tick(8); g.alu_cp(0xFE);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5868;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5865;
                if g.should_yield() { return; }
                continue;
            }
            0x5865 => {
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x586E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5868;
                if g.should_yield() { return; }
                continue;
            }
            0x5868 => {
                g.tick(16); g.push16(0x586B); g.pc = 0x22AA; return;
            }
            0x586B => {
                g.tick(16);
                g.pc = 0x58D3;
                if g.should_yield() { return; }
                continue;
            }
            0x586E => {
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.h = 0x00;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12); g.set_de(0x4000);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xC0EC, g.a);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xC0ED, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0xC0);
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rlca();
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x5887;
                if g.should_yield() { return; }
            }
            0x5887 => {
                g.tick(4); let v_t = g.c; g.d = v_t;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.a = g.read8(0xC0EC);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(12); g.a = g.read8(0xC0ED);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0xC026);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58C3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58A6;
                if g.should_yield() { return; }
                continue;
            }
            0x58A6 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.alu_cp(0x07);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58BA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58AB;
                if g.should_yield() { return; }
                continue;
            }
            0x58AB => {
                g.tick(12); g.a = g.read8(0xC001);
                g.tick(8); g.alu_cp(0x14);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x58B3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58B2;
                if g.should_yield() { return; }
                continue;
            }
            0x58B2 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x58B3 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x14);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58C3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58B8;
                if g.should_yield() { return; }
                continue;
            }
            0x58B8 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x58C3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58BA;
                if g.should_yield() { return; }
                continue;
            }
            0x58BA => {
                g.tick(12); g.a = g.read8(0xC001);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58C3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58C0;
                if g.should_yield() { return; }
                continue;
            }
            0x58C0 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x58C3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58C2;
                if g.should_yield() { return; }
                continue;
            }
            0x58C2 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x58C3 => {
                g.tick(16); g.push16(0x58C6); g.pc = 0x22C0; return;
            }
            0x58C6 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x58D3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x58CB;
                if g.should_yield() { return; }
                continue;
            }
            0x58CB => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(16);
                g.pc = 0x5887;
                if g.should_yield() { return; }
                continue;
            }
            0x58CF => {
                g.tick(16); g.push16(0x58D2); g.pc = 0x22D6; return;
            }
            0x58D2 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x58D3 => {
                g.tick(12); g.a = g.read8(0xC001);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.h = 0x00;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12); g.set_de(0x4000);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(12); g.set_hl(0xC006);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rlca();
                g.tick(8); g.alu_and(0x03);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.c; g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.c = 0x00;
                g.pc = 0x58F5;
                if g.should_yield() { return; }
            }
            0x58F5 => {
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58FD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58F8;
                if g.should_yield() { return; }
                continue;
            }
            0x58F8 => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x58F5;
                if g.should_yield() { return; }
                continue;
            }
            0x58FD => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_cp(0x03);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x590D;
                    return;
                }
                g.tick(8);
                g.pc = 0x5907;
                if g.should_yield() { return; }
                continue;
            }
            0x5907 => {
                g.tick(12); g.set_hl(0xC02E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                g.pc = 0x590D;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_02_590d(g: &mut Gb) {
    loop {
        match g.pc {
            0x590D => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_hl(0xC026);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.a = g.read8(0xC001);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58F5;
                    return;
                }
                g.tick(8);
                g.pc = 0x592D;
                if g.should_yield() { return; }
                continue;
            }
            0x592D => {
                g.tick(12); g.a = g.read8(0xC001);
                g.tick(8); g.alu_cp(0x14);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5936;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5934;
                if g.should_yield() { return; }
                continue;
            }
            0x5934 => {
                g.tick(12);
                g.pc = 0x5960;
                if g.should_yield() { return; }
                continue;
            }
            0x5936 => {
                g.tick(12); g.a = g.read8(0xC001);
                g.tick(8); g.alu_cp(0x86);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5960;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x593D;
                if g.should_yield() { return; }
                continue;
            }
            0x593D => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5941;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x593F;
                if g.should_yield() { return; }
                continue;
            }
            0x593F => {
                g.tick(12);
                g.pc = 0x5960;
                if g.should_yield() { return; }
                continue;
            }
            0x5941 => {
                g.tick(12); g.set_hl(0xC02A);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC012);
                g.tick(12); g.set_de(0x5961);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xC005);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5960;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5957;
                if g.should_yield() { return; }
                continue;
            }
            0x5957 => {
                g.tick(8); g.a = g.read8(0xFF24);
                g.tick(12); g.write8(0xC005, g.a);
                g.tick(8); g.a = 0x77;
                g.tick(8); g.write8(0xFF24, g.a);
                g.pc = 0x5960;
                if g.should_yield() { return; }
            }
            0x5960 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5972 => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.a = g.read8(0xD354);
                g.tick(8); g.alu_and(0x30);
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0x5985);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x59BD => {
                g.tick(8); g.c = 0x02;
                g.tick(8); g.a = 0xDE;
                g.tick(16); g.push16(0x59C4); g.pc = 0x2211; return;
            }
            0x59C4 => {
                g.tick(12); g.set_hl(0xC006);
                g.tick(12); g.set_de(0x7075);
                g.tick(16); g.push16(0x59CD); g.pc = 0x59D6; return;
            }
            0x59CD => {
                g.tick(12); g.set_de(0x70F0);
                g.tick(16); g.push16(0x59D3); g.pc = 0x59D6; return;
            }
            0x59D3 => {
                g.tick(12); g.set_de(0x7188);
                g.pc = 0x59D6;
                if g.should_yield() { return; }
            }
            0x59D6 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x59DB => {
                g.tick(8); g.c = 0x02;
                g.tick(8); g.a = 0xDE;
                g.tick(16); g.push16(0x59E2); g.pc = 0x2211; return;
            }
            0x59E2 => {
                g.tick(12); g.set_de(0x6FEC);
                g.tick(12);
                g.pc = 0x59ED;
                if g.should_yield() { return; }
                continue;
            }
            0x59E7 => {
                g.tick(16); g.push16(0x59EA); g.pc = 0x59BD; return;
            }
            0x59EA => {
                g.tick(12); g.set_de(0x706E);
                g.pc = 0x59ED;
                if g.should_yield() { return; }
            }
            0x59ED => {
                g.tick(12); g.set_hl(0xC006);
                g.tick(16);
                g.pc = 0x59D6;
                if g.should_yield() { return; }
                continue;
            }
            0x59F4 => {
                g.tick(8); g.a = 0x0A;
                g.tick(12); g.write8(0xCFC7, g.a);
                g.tick(12); g.write8(0xCFC8, g.a);
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCFC6, g.a);
                g.tick(8); g.c = 0x64;
                g.tick(16); g.push16(0x5A06); g.pc = 0x372F; return;
            }
            0x5A06 => {
                g.tick(8); g.c = 0x02;
                g.tick(8); g.a = 0xC3;
                g.tick(16); g.push16(0x5A0D); g.pc = 0x2211; return;
            }
            0x5A0D => {
                g.tick(12); g.set_hl(0xC006);
                g.tick(12); g.set_de(0x6942);
                g.tick(16);
                g.pc = 0x59D6;
                if g.should_yield() { return; }
                continue;
            }
            0x5E22 => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                if !g.flag_z() {
                    g.tick(16); g.push16(0x5E26); g.pc = 0x03B0; return;
                }
                g.tick(12);
                g.pc = 0x5E26;
                if g.should_yield() { return; }
                continue;
            }
            0x5E26 => {
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5E30;
                if g.should_yield() { return; }
                continue;
            }
            0x5E30 => {
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_t = g.d; g.alu_or(v_t);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0xB0DC;
                    return;
                }
                g.tick(12);
                g.pc = 0x5E3B;
                if g.should_yield() { return; }
                continue;
            }
            0x5E3B => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x03B1;
                    return;
                }
                g.tick(12);
                g.pc = 0x5E3F;
                if g.should_yield() { return; }
                continue;
            }
            0x5E3F => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(16);
                g.pc = 0x03B0;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

