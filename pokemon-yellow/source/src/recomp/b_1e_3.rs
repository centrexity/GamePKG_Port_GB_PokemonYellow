// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x1E (part 3).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_1e_7d1d(g: &mut Gb) {
    loop {
        match g.pc {
            0x7D1D => {
                g.tick(4);
                g.tick(4);
                g.tick(12); g.write8(0x001D, (g.sp & 0xFF) as u8); g.write8(0x001E, (g.sp >> 8) as u8);
                g.tick(4); g.do_stop(); g.pc = 0x7D24; return;
            }
            0x7D24 => {
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4);
                g.pc = 0x7D26;
                if g.should_yield() { return; }
            }
            0x7D26 => {
                g.tick(4); g.do_stop(); g.pc = 0x7D28; return;
            }
            0x7D28 => {
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7D2C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7D2C;
                if g.should_yield() { return; }
                continue;
            }
            0x7D2C => {
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7D38;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7D30;
                if g.should_yield() { return; }
                continue;
            }
            0x7D30 => {
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4);
                g.tick(4);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4);
                g.tick(12); g.write8(0x1300, (g.sp & 0xFF) as u8); g.write8(0x1301, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(12); g.set_bc(0x0000);
                g.pc = 0x7D3E;
                if g.should_yield() { return; }
            }
            0x7D38 => {
                g.tick(4);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4);
                g.tick(12); g.set_bc(0x0000);
                g.pc = 0x7D3E;
                if g.should_yield() { return; }
            }
            0x7D3E => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4);
                g.tick(4);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4);
                g.tick(4);
                g.tick(12); g.write8(0x2003, (g.sp & 0xFF) as u8); g.write8(0x2004, (g.sp >> 8) as u8);
                g.tick(12); g.write8(0x1300, (g.sp & 0xFF) as u8); g.write8(0x1301, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(12); g.write8(0x1308, (g.sp & 0xFF) as u8); g.write8(0x1309, (g.sp >> 8) as u8);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7D53;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7D52;
                if g.should_yield() { return; }
                continue;
            }
            0x7D52 => {
                g.tick(4);
                g.pc = 0x7D53;
                if g.should_yield() { return; }
            }
            0x7D53 => {
                g.tick(4);
                g.tick(8); g.b = 0x00;
                g.tick(12); g.write8(0x0000, (g.sp & 0xFF) as u8); g.write8(0x0001, (g.sp >> 8) as u8);
                g.tick(8); g.l = 0x00;
                g.tick(4);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7D8C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7D5E;
                if g.should_yield() { return; }
                continue;
            }
            0x7D5E => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7D90;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7D60;
                if g.should_yield() { return; }
                continue;
            }
            0x7D60 => {
                g.tick(4);
                g.tick(8); g.l = 0x40;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7D95;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7D65;
                if g.should_yield() { return; }
                continue;
            }
            0x7D65 => {
                g.tick(8); g.l = 0x60;
                g.tick(4);
                g.tick(12);
                g.pc = 0x7D99;
                if g.should_yield() { return; }
                continue;
            }
            0x7D8C => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7D9E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7D8E;
                if g.should_yield() { return; }
                continue;
            }
            0x7D8E => {
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(4);
                g.pc = 0x7D90;
                if g.should_yield() { return; }
            }
            0x7D90 => {
                g.tick(4); g.do_stop(); g.pc = 0x7D92; return;
            }
            0x7D92 => {
                g.tick(8); g.a = 0x00;
                g.tick(4); g.do_stop(); g.pc = 0x7D96; return;
            }
            0x7D95 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7DD5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7D97;
                if g.should_yield() { return; }
                continue;
            }
            0x7D96 => {
                g.tick(8); g.a = 0x20;
                g.tick(12); g.write8(0x0000, (g.sp & 0xFF) as u8); g.write8(0x0001, (g.sp >> 8) as u8);
                g.tick(8); g.l = 0x00;
                g.tick(4);
                g.pc = 0x7D9E;
                if g.should_yield() { return; }
            }
            0x7D97 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7DA1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7D99;
                if g.should_yield() { return; }
                continue;
            }
            0x7D99 => {
                g.tick(4);
                g.tick(4);
                g.tick(8); g.l = 0x00;
                g.tick(4);
                g.pc = 0x7D9E;
                if g.should_yield() { return; }
            }
            0x7D9E => {
                g.tick(4); g.do_stop(); g.pc = 0x7DA0; return;
            }
            0x7DA0 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7DB2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7DA2;
                if g.should_yield() { return; }
                continue;
            }
            0x7DA1 => {
                g.tick(4); g.do_stop(); g.pc = 0x7DA3; return;
            }
            0x7DA2 => {
                g.tick(4);
                g.pc = 0x7DA3;
                if g.should_yield() { return; }
            }
            0x7DA3 => {
                g.tick(8); g.l = 0x40;
                g.tick(4); g.do_stop(); g.pc = 0x7DA7; return;
            }
            0x7DA7 => {
                g.tick(8); g.l = 0x60;
                g.tick(4);
                g.tick(12); g.write8(0x002F, (g.sp & 0xFF) as u8); g.write8(0x0030, (g.sp >> 8) as u8);
                g.tick(4); g.do_stop(); g.pc = 0x7DAF; return;
            }
            0x7DAF => {
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(4);
                g.tick(12); g.write8(0x3E00, (g.sp & 0xFF) as u8); g.write8(0x3E01, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(12); g.write8(0x3E10, (g.sp & 0xFF) as u8); g.write8(0x3E11, (g.sp >> 8) as u8);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7DBC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7DBA;
                if g.should_yield() { return; }
                continue;
            }
            0x7DB2 => {
                g.tick(4);
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0x3E10, (g.sp & 0xFF) as u8); g.write8(0x3E11, (g.sp >> 8) as u8);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7DBC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7DBA;
                if g.should_yield() { return; }
                continue;
            }
            0x7DBA => {
                g.tick(4);
                g.tick(4);
                g.pc = 0x7DBC;
                if g.should_yield() { return; }
            }
            0x7DBC => {
                g.tick(8); g.e = 0x00;
                g.tick(4);
                g.tick(12); g.write8(0x001F, (g.sp & 0xFF) as u8); g.write8(0x0020, (g.sp >> 8) as u8);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4);
                g.tick(4);
                g.tick(12); g.write8(0x2048, (g.sp & 0xFF) as u8); g.write8(0x2049, (g.sp >> 8) as u8);
                g.tick(12); g.write8(0x1200, (g.sp & 0xFF) as u8); g.write8(0x1201, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(12); g.write8(0x1208, (g.sp & 0xFF) as u8); g.write8(0x1209, (g.sp >> 8) as u8);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7DD8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7DD4;
                if g.should_yield() { return; }
                continue;
            }
            0x7DD1 => {
                g.tick(4); g.write8(g.de(), g.a);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7DD8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7DD4;
                if g.should_yield() { return; }
                continue;
            }
            0x7DD4 => {
                g.tick(4);
                g.pc = 0x7DD5;
                if g.should_yield() { return; }
            }
            0x7DD5 => {
                g.tick(4);
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4);
                g.pc = 0x7DD8;
                if g.should_yield() { return; }
            }
            0x7DD8 => {
                g.tick(4);
                g.tick(12); g.write8(0x0007, (g.sp & 0xFF) as u8); g.write8(0x0008, (g.sp >> 8) as u8);
                g.tick(12); g.write8(0x1600, (g.sp & 0xFF) as u8); g.write8(0x1601, (g.sp >> 8) as u8);
                g.pc = 0x7DDF;
                return;
            }
            0x7DDB => {
                g.tick(4);
                g.tick(12); g.write8(0x1600, (g.sp & 0xFF) as u8); g.write8(0x1601, (g.sp >> 8) as u8);
                g.pc = 0x7DDF;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1e_7ddf(g: &mut Gb) {
    loop {
        match g.pc {
            0x7DDF => {
                g.tick(4);
                g.tick(12); g.write8(0x1708, (g.sp & 0xFF) as u8); g.write8(0x1709, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.pc = 0x7DE5;
                if g.should_yield() { return; }
            }
            0x7DE5 => {
                g.tick(4);
                g.tick(4);
                g.tick(4); g.op_rlca();
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7DEA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7DEA;
                if g.should_yield() { return; }
                continue;
            }
            0x7DE9 => {
                g.tick(4);
                g.pc = 0x7DEA;
                if g.should_yield() { return; }
            }
            0x7DEA => {
                g.tick(12); g.write8(0x204A, (g.sp & 0xFF) as u8); g.write8(0x204B, (g.sp >> 8) as u8);
                g.tick(12); g.write8(0x1700, (g.sp & 0xFF) as u8); g.write8(0x1701, (g.sp >> 8) as u8);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7DFA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7DF2;
                if g.should_yield() { return; }
                continue;
            }
            0x7DEF => {
                g.tick(4); g.op_rla();
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7DFA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7DF2;
                if g.should_yield() { return; }
                continue;
            }
            0x7DF2 => {
                g.tick(12); g.write8(0x2016, (g.sp & 0xFF) as u8); g.write8(0x2017, (g.sp >> 8) as u8);
                g.tick(4); g.op_rlca();
                g.tick(4);
                g.tick(4); g.do_stop(); g.pc = 0x7DF9; return;
            }
            0x7DF3 => {
                g.tick(8); g.d = 0x20;
                g.tick(4); g.op_rlca();
                g.tick(4);
                g.tick(4); g.do_stop(); g.pc = 0x7DF9; return;
            }
            0x7DF9 => {
                g.tick(4);
                g.pc = 0x7DFA;
                if g.should_yield() { return; }
            }
            0x7DFA => {
                g.tick(12); g.set_bc(0x2F08);
                g.pc = 0x7DFD;
                if g.should_yield() { return; }
            }
            0x7DFB => {
                g.tick(12); g.write8(0x002F, (g.sp & 0xFF) as u8); g.write8(0x0030, (g.sp >> 8) as u8);
                g.tick(12); g.set_bc(0x2F18);
                g.tick(4);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4);
                g.tick(8); g.l = 0x00;
                g.tick(4); g.write8(g.bc(), g.a);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7E37;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7E09;
                if g.should_yield() { return; }
                continue;
            }
            0x7DFD => {
                g.tick(4);
                g.tick(12); g.set_bc(0x2F18);
                g.tick(4);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4);
                g.tick(8); g.l = 0x00;
                g.tick(4); g.write8(g.bc(), g.a);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7E37;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7E09;
                if g.should_yield() { return; }
                continue;
            }
            0x7E05 => {
                g.tick(4);
                g.tick(4); g.write8(g.bc(), g.a);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7E37;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7E09;
                if g.should_yield() { return; }
                continue;
            }
            0x7E09 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7E15;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7E0B;
                if g.should_yield() { return; }
                continue;
            }
            0x7E0B => {
                g.tick(4);
                g.tick(8); g.a = 0x00;
                g.tick(4); g.a = g.read8(g.bc());
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7E4F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7E11;
                if g.should_yield() { return; }
                continue;
            }
            0x7E11 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7E17;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7E13;
                if g.should_yield() { return; }
                continue;
            }
            0x7E13 => {
                g.tick(4);
                g.tick(4); g.write8(g.bc(), g.a);
                g.pc = 0x7E15;
                if g.should_yield() { return; }
            }
            0x7E15 => {
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(4);
                g.pc = 0x7E17;
                if g.should_yield() { return; }
            }
            0x7E17 => {
                g.tick(4);
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_t = g.h; g.c = v_t;
                g.tick(4);
                g.tick(12); g.write8(0x4C00, (g.sp & 0xFF) as u8); g.write8(0x4C01, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(12); g.write8(0x4B08, (g.sp & 0xFF) as u8); g.write8(0x4B09, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(12); g.set_bc(0x0000);
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.tick(4);
                g.tick(12); g.set_bc(0x0000);
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(4);
                g.tick(4); g.do_stop(); g.pc = 0x7E2F; return;
            }
            0x7E2F => {
                g.tick(4); g.do_stop(); g.pc = 0x7E31; return;
            }
            0x7E31 => {
                g.tick(4); g.do_stop(); g.pc = 0x7E33; return;
            }
            0x7E33 => {
                g.tick(4); g.do_stop(); g.pc = 0x7E35; return;
            }
            0x7E35 => {
                g.tick(4); g.do_stop(); g.pc = 0x7E37; return;
            }
            0x7E37 => {
                g.tick(4); g.do_stop(); g.pc = 0x7E39; return;
            }
            0x7E39 => {
                g.tick(4); g.do_stop(); g.pc = 0x7E3B; return;
            }
            0x7E3B => {
                g.tick(12);
                g.pc = 0x7EA5;
                return;
            }
            0x7E4F => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7DD1;
                    return;
                }
                g.tick(8);
                g.pc = 0x7E51;
                if g.should_yield() { return; }
                continue;
            }
            0x7E51 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7DDB;
                    return;
                }
                g.tick(8);
                g.pc = 0x7E53;
                if g.should_yield() { return; }
                continue;
            }
            0x7E53 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7DE5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7E55;
                if g.should_yield() { return; }
                continue;
            }
            0x7E55 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7DEF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7E57;
                if g.should_yield() { return; }
                continue;
            }
            0x7E57 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7EC1;
                    return;
                }
                g.tick(8);
                g.pc = 0x7E59;
                if g.should_yield() { return; }
                continue;
            }
            0x7E59 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7ECB;
                    return;
                }
                g.tick(8);
                g.pc = 0x7E5B;
                if g.should_yield() { return; }
                continue;
            }
            0x7E5B => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7ED5;
                    return;
                }
                g.tick(8);
                g.pc = 0x7E5D;
                if g.should_yield() { return; }
                continue;
            }
            0x7E5D => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7DDF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7E5F;
                if g.should_yield() { return; }
                continue;
            }
            0x7E5F => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7DE9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7E61;
                if g.should_yield() { return; }
                continue;
            }
            0x7E61 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7ECB;
                    return;
                }
                g.tick(8);
                g.pc = 0x7E63;
                if g.should_yield() { return; }
                continue;
            }
            0x7E63 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7ED5;
                    return;
                }
                g.tick(8);
                g.pc = 0x7E65;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1e_7e65(g: &mut Gb) {
    loop {
        match g.pc {
            0x7E65 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7EDF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7E67;
                if g.should_yield() { return; }
                continue;
            }
            0x7E67 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7DE9;
                    return;
                }
                g.tick(8);
                g.pc = 0x7E69;
                if g.should_yield() { return; }
                continue;
            }
            0x7E69 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7DFB;
                    return;
                }
                g.tick(8);
                g.pc = 0x7E6B;
                if g.should_yield() { return; }
                continue;
            }
            0x7E6B => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7E05;
                    return;
                }
                g.tick(8);
                g.pc = 0x7E6D;
                if g.should_yield() { return; }
                continue;
            }
            0x7E6D => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7ED7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7E6F;
                if g.should_yield() { return; }
                continue;
            }
            0x7E6F => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7EE9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7E71;
                if g.should_yield() { return; }
                continue;
            }
            0x7E71 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7DF3;
                    return;
                }
                g.tick(8);
                g.pc = 0x7E73;
                if g.should_yield() { return; }
                continue;
            }
            0x7E73 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7DFD;
                    return;
                }
                g.tick(8);
                g.pc = 0x7E75;
                if g.should_yield() { return; }
                continue;
            }
            0x7E75 => {
                g.tick(4);
                g.tick(4); let v_t = g.b; g.l = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); g.do_stop(); g.pc = 0x7E83; return;
            }
            0x7E83 => {
                g.tick(12);
                g.pc = 0x7EE5;
                if g.should_yield() { return; }
                continue;
            }
            0x7EA5 => {
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(8); g.a = 0x6E;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7F27;
                    return;
                }
                g.tick(8);
                g.pc = 0x7EAB;
                if g.should_yield() { return; }
                continue;
            }
            0x7EAB => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7E37;
                    return;
                }
                g.tick(8);
                g.pc = 0x7EAD;
                if g.should_yield() { return; }
                continue;
            }
            0x7EAD => {
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4);
                g.tick(4);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7EED;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7EB5;
                if g.should_yield() { return; }
                continue;
            }
            0x7EB5 => {
                g.tick(4); let v_t = g.b; g.d = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7F08;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7EB8;
                if g.should_yield() { return; }
                continue;
            }
            0x7EB8 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7F0A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7EBA;
                if g.should_yield() { return; }
                continue;
            }
            0x7EBA => {
                g.tick(4);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.pc = 0x7EC1;
                if g.should_yield() { return; }
            }
            0x7EC1 => {
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.h; g.c = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.pc = 0x7ECB;
                if g.should_yield() { return; }
            }
            0x7ECB => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7F25;
                    return;
                }
                g.tick(8);
                g.pc = 0x7ECD;
                if g.should_yield() { return; }
                continue;
            }
            0x7ECD => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7F2B;
                    return;
                }
                g.tick(8);
                g.pc = 0x7ECF;
                if g.should_yield() { return; }
                continue;
            }
            0x7ECF => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7F35;
                    return;
                }
                g.tick(8);
                g.pc = 0x7ED1;
                if g.should_yield() { return; }
                continue;
            }
            0x7ED1 => {
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(8); g.alu_add_hl(g.sp);
                g.pc = 0x7ED5;
                if g.should_yield() { return; }
            }
            0x7ED5 => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.pc = 0x7ED7;
                if g.should_yield() { return; }
            }
            0x7ED7 => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.b; g.l = v_t;
                g.pc = 0x7EDF;
                if g.should_yield() { return; }
            }
            0x7EDF => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.l = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.pc = 0x7EE5;
                if g.should_yield() { return; }
            }
            0x7EE5 => {
                g.tick(4); let v_t = g.b; g.l = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.pc = 0x7EE9;
                if g.should_yield() { return; }
            }
            0x7EE9 => {
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.b; g.l = v_t;
                g.tick(4);
                g.pc = 0x7EED;
                if g.should_yield() { return; }
            }
            0x7EED => {
                g.tick(4);
                g.tick(4);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7F31;
                    return;
                }
                g.tick(8);
                g.pc = 0x7EF1;
                if g.should_yield() { return; }
                continue;
            }
            0x7EF1 => {
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(4); let v_t = g.h; g.c = v_t;
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(4); g.do_stop(); g.pc = 0x7EFF; return;
            }
            0x7EFF => {
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_t = g.b; g.h = v_t;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7F77;
                    return;
                }
                g.tick(8);
                g.pc = 0x7F05;
                if g.should_yield() { return; }
                continue;
            }
            0x7F05 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.pc = 0x7F08;
                if g.should_yield() { return; }
            }
            0x7F08 => {
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7F6D;
                    return;
                }
                g.tick(8);
                g.pc = 0x7F0B;
                if g.should_yield() { return; }
                continue;
            }
            0x7F0A => {
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.pc = 0x7F0B;
                if g.should_yield() { return; }
            }
            0x7F0B => {
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4);
                g.tick(4); g.a = g.read8(g.bc());
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7F41;
                    return;
                }
                g.tick(8);
                g.pc = 0x7F11;
                if g.should_yield() { return; }
                continue;
            }
            0x7F11 => {
                g.tick(4);
                g.tick(4); let v_t = g.b; g.c = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7F5D;
                    return;
                }
                g.tick(8);
                g.pc = 0x7F15;
                if g.should_yield() { return; }
                continue;
            }
            0x7F15 => {
                g.tick(4);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7F48;
                    return;
                }
                g.tick(8);
                g.pc = 0x7F18;
                if g.should_yield() { return; }
                continue;
            }
            0x7F18 => {
                g.tick(4);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7F63;
                    return;
                }
                g.tick(8);
                g.pc = 0x7F1B;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1e_7f1b(g: &mut Gb) {
    loop {
        match g.pc {
            0x7F1B => {
                g.tick(4);
                g.tick(4); let v_t = g.d; g.c = v_t;
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.c = v_t;
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.pc = 0x7F25;
                if g.should_yield() { return; }
            }
            0x7F25 => {
                g.tick(4); let v_t = g.b; g.l = v_t;
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.pc = 0x7F27;
                if g.should_yield() { return; }
            }
            0x7F27 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7F39;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7F29;
                if g.should_yield() { return; }
                continue;
            }
            0x7F29 => {
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); g.do_stop(); g.pc = 0x7F2C; return;
            }
            0x7F2B => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7F55;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7F2D;
                if g.should_yield() { return; }
                continue;
            }
            0x7F2C => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7F76;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7F2E;
                if g.should_yield() { return; }
                continue;
            }
            0x7F2D => {
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.pc = 0x7F2E;
                if g.should_yield() { return; }
            }
            0x7F2E => {
                g.tick(12);
                g.pc = 0x7F70;
                if g.should_yield() { return; }
                continue;
            }
            0x7F31 => {
                g.tick(4); let v_t = g.b; g.c = v_t;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7F74;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7F34;
                if g.should_yield() { return; }
                continue;
            }
            0x7F34 => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.pc = 0x7F35;
                if g.should_yield() { return; }
            }
            0x7F35 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7F87;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7F37;
                if g.should_yield() { return; }
                continue;
            }
            0x7F37 => {
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7F9D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7F39;
                if g.should_yield() { return; }
                continue;
            }
            0x7F39 => {
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7F79;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7F41;
                if g.should_yield() { return; }
                continue;
            }
            0x7F41 => {
                g.tick(4); g.do_stop(); g.pc = 0x7F43; return;
            }
            0x7F43 => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.e = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7FA1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7F49;
                if g.should_yield() { return; }
                continue;
            }
            0x7F48 => {
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.pc = 0x7F49;
                if g.should_yield() { return; }
            }
            0x7F49 => {
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); let v_t = g.b; g.l = v_t;
                g.tick(4);
                g.tick(12);
                g.pc = 0x7F7A;
                if g.should_yield() { return; }
                continue;
            }
            0x7F55 => {
                g.tick(4); let v_t = g.b; g.c = v_t;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7F60;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7F58;
                if g.should_yield() { return; }
                continue;
            }
            0x7F58 => {
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.pc = 0x7F5D;
                if g.should_yield() { return; }
            }
            0x7F5D => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7FBF;
                    return;
                }
                g.tick(8);
                g.pc = 0x7F5F;
                if g.should_yield() { return; }
                continue;
            }
            0x7F5F => {
                g.tick(12); g.write8(0x3860, (g.sp & 0xFF) as u8); g.write8(0x3861, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.pc = 0x7F63;
                if g.should_yield() { return; }
            }
            0x7F60 => {
                g.tick(4); let v_t = g.b; g.h = v_t;
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7FD3;
                    return;
                }
                g.tick(8);
                g.pc = 0x7F63;
                if g.should_yield() { return; }
                continue;
            }
            0x7F63 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7FD1;
                    return;
                }
                g.tick(8);
                g.pc = 0x7F65;
                if g.should_yield() { return; }
                continue;
            }
            0x7F65 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7FCB;
                    return;
                }
                g.tick(8);
                g.pc = 0x7F67;
                if g.should_yield() { return; }
                continue;
            }
            0x7F67 => {
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); let v_t = g.h; g.write8(g.hl(), v_t);
                g.tick(8); g.l = 0x74;
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.pc = 0x7F6D;
                if g.should_yield() { return; }
            }
            0x7F6D => {
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(12); g.sp = 0x4C70;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7FAF;
                    return;
                }
                g.tick(8);
                g.pc = 0x7F74;
                if g.should_yield() { return; }
                continue;
            }
            0x7F70 => {
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.h; g.c = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7FAF;
                    return;
                }
                g.tick(8);
                g.pc = 0x7F74;
                if g.should_yield() { return; }
                continue;
            }
            0x7F74 => {
                g.tick(4);
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.pc = 0x7F76;
                if g.should_yield() { return; }
            }
            0x7F76 => {
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.pc = 0x7F77;
                if g.should_yield() { return; }
            }
            0x7F77 => {
                g.tick(8); g.h = 0x60;
                g.pc = 0x7F79;
                if g.should_yield() { return; }
            }
            0x7F79 => {
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.pc = 0x7F7A;
                if g.should_yield() { return; }
            }
            0x7F7A => {
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7FCD;
                    return;
                }
                g.tick(8);
                g.pc = 0x7F7D;
                if g.should_yield() { return; }
                continue;
            }
            0x7F7D => {
                g.tick(8); g.e = 0x60;
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(8); g.d = 0x60;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.pc = 0x7F87;
                if g.should_yield() { return; }
            }
            0x7F87 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(12);
                g.pc = 0x7FD7;
                return;
            }
            0x7F9D => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.pc = 0x7FA1;
                if g.should_yield() { return; }
            }
            0x7FA1 => {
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
                g.pc = 0x7FAF;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1e_7faf(g: &mut Gb) {
    loop {
        match g.pc {
            0x7FAF => {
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
                g.pc = 0x7FBF;
                if g.should_yield() { return; }
            }
            0x7FBF => {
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
                g.pc = 0x7FCB;
                if g.should_yield() { return; }
            }
            0x7FCB => {
                g.tick(4);
                g.tick(4);
                g.pc = 0x7FCD;
                if g.should_yield() { return; }
            }
            0x7FCD => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.pc = 0x7FD1;
                if g.should_yield() { return; }
            }
            0x7FD1 => {
                g.tick(4);
                g.tick(4);
                g.pc = 0x7FD3;
                if g.should_yield() { return; }
            }
            0x7FD3 => {
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.pc = 0x7FD7;
                if g.should_yield() { return; }
            }
            0x7FD7 => {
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

