// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x01 (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_01_4000(g: &mut Gb) {
    loop {
        match g.pc {
            0x4000 => {
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.e; g.d = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.l; g.write8(g.hl(), v_t);
                g.tick(4);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.l; g.write8(g.hl(), v_t);
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_sub(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_xor(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_xor(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                g.tick(4);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0xDB40;
                    return;
                }
                g.tick(12);
                g.pc = 0x401B;
                if g.should_yield() { return; }
                continue;
            }
            0x401B => {
                g.tick(4);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0xDB40;
                    return;
                }
                g.tick(12);
                g.pc = 0x401F;
                if g.should_yield() { return; }
                continue;
            }
            0x401F => {
                g.tick(4);
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4);
                g.pc = 0x403E;
                if g.should_yield() { return; }
            }
            0x403E => {
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(4);
                g.pc = 0x4040;
                return;
            }
            0x4042 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(12); g.write8(0x0001, (g.sp & 0xFF) as u8); g.write8(0x0002, (g.sp >> 8) as u8);
                g.tick(12); g.write8(0x0200, (g.sp & 0xFF) as u8); g.write8(0x0201, (g.sp >> 8) as u8);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(12); g.write8(0x0308, (g.sp & 0xFF) as u8); g.write8(0x0309, (g.sp >> 8) as u8);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.pc = 0x4053;
                if g.should_yield() { return; }
            }
            0x4053 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4);
                g.tick(4);
                g.tick(12); g.write8(0x0081, (g.sp & 0xFF) as u8); g.write8(0x0082, (g.sp >> 8) as u8);
                g.tick(12); g.write8(0x8200, (g.sp & 0xFF) as u8); g.write8(0x8201, (g.sp >> 8) as u8);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(12); g.write8(0x8308, (g.sp & 0xFF) as u8); g.write8(0x8309, (g.sp >> 8) as u8);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.pc = 0x4064;
                if g.should_yield() { return; }
            }
            0x4064 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4);
                g.tick(12); g.write8(0x2080, (g.sp & 0xFF) as u8); g.write8(0x2081, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4076;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x406E;
                if g.should_yield() { return; }
                continue;
            }
            0x406E => {
                g.tick(12); g.write8(0x2282, (g.sp & 0xFF) as u8); g.write8(0x2283, (g.sp >> 8) as u8);
                g.tick(12); g.write8(0x8300, (g.sp & 0xFF) as u8); g.write8(0x8301, (g.sp >> 8) as u8);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x4075;
                if g.should_yield() { return; }
            }
            0x4075 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.pc = 0x4076;
                if g.should_yield() { return; }
            }
            0x4076 => {
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4);
                g.tick(4);
                g.tick(12); g.write8(0x0005, (g.sp & 0xFF) as u8); g.write8(0x0006, (g.sp >> 8) as u8);
                g.tick(12); g.write8(0x0600, (g.sp & 0xFF) as u8); g.write8(0x0601, (g.sp >> 8) as u8);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(12); g.write8(0x0708, (g.sp & 0xFF) as u8); g.write8(0x0709, (g.sp >> 8) as u8);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.pc = 0x4086;
                if g.should_yield() { return; }
            }
            0x4086 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4);
                g.tick(4);
                g.tick(12); g.write8(0x0085, (g.sp & 0xFF) as u8); g.write8(0x0086, (g.sp >> 8) as u8);
                g.tick(12); g.write8(0x8600, (g.sp & 0xFF) as u8); g.write8(0x8601, (g.sp >> 8) as u8);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(12); g.write8(0x8708, (g.sp & 0xFF) as u8); g.write8(0x8709, (g.sp >> 8) as u8);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.pc = 0x4097;
                if g.should_yield() { return; }
            }
            0x4097 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4);
                g.tick(12); g.write8(0x2084, (g.sp & 0xFF) as u8); g.write8(0x2085, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x40A9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x40A1;
                if g.should_yield() { return; }
                continue;
            }
            0x40A1 => {
                g.tick(12); g.write8(0x2286, (g.sp & 0xFF) as u8); g.write8(0x2287, (g.sp >> 8) as u8);
                g.tick(12); g.write8(0x8700, (g.sp & 0xFF) as u8); g.write8(0x8701, (g.sp >> 8) as u8);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x40A8;
                if g.should_yield() { return; }
            }
            0x40A8 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.pc = 0x40A9;
                if g.should_yield() { return; }
            }
            0x40A9 => {
                g.tick(4);
                g.tick(4);
                g.tick(12); g.write8(0x0000, (g.sp & 0xFF) as u8); g.write8(0x0001, (g.sp >> 8) as u8);
                g.tick(12); g.write8(0x0009, (g.sp & 0xFF) as u8); g.write8(0x000A, (g.sp >> 8) as u8);
                g.tick(12); g.write8(0x0A00, (g.sp & 0xFF) as u8); g.write8(0x0A01, (g.sp >> 8) as u8);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(12); g.write8(0x0B08, (g.sp & 0xFF) as u8); g.write8(0x0B09, (g.sp >> 8) as u8);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.pc = 0x40B9;
                if g.should_yield() { return; }
            }
            0x40B9 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4);
                g.tick(4);
                g.tick(12); g.write8(0x0089, (g.sp & 0xFF) as u8); g.write8(0x008A, (g.sp >> 8) as u8);
                g.tick(12); g.write8(0x8A00, (g.sp & 0xFF) as u8); g.write8(0x8A01, (g.sp >> 8) as u8);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(12); g.write8(0x8B08, (g.sp & 0xFF) as u8); g.write8(0x8B09, (g.sp >> 8) as u8);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.pc = 0x40CA;
                if g.should_yield() { return; }
            }
            0x40CA => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4);
                g.tick(12); g.write8(0x2008, (g.sp & 0xFF) as u8); g.write8(0x2009, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(4);
                g.tick(8); g.alu_add_hl(g.bc());
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x40DC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x40D4;
                if g.should_yield() { return; }
                continue;
            }
            0x40D4 => {
                g.tick(12); g.write8(0x220A, (g.sp & 0xFF) as u8); g.write8(0x220B, (g.sp >> 8) as u8);
                g.tick(12); g.write8(0x0B00, (g.sp & 0xFF) as u8); g.write8(0x0B01, (g.sp >> 8) as u8);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.pc = 0x40DC;
                if g.should_yield() { return; }
            }
            0x40DC => {
                g.tick(4);
                g.tick(12); g.write8(0x2088, (g.sp & 0xFF) as u8); g.write8(0x2089, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_t = g.c; g.alu_adc(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x40ED;
                    return;
                }
                g.tick(8);
                g.pc = 0x40E5;
                if g.should_yield() { return; }
                continue;
            }
            0x40E5 => {
                g.tick(12); g.write8(0x228A, (g.sp & 0xFF) as u8); g.write8(0x228B, (g.sp >> 8) as u8);
                g.tick(12); g.write8(0x8B00, (g.sp & 0xFF) as u8); g.write8(0x8B01, (g.sp >> 8) as u8);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.alu_add_hl(g.bc());
                g.pc = 0x40ED;
                return;
            }
            0x4111 => {
                g.tick(12); g.set_hl(0xCCE9);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x411E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4118;
                if g.should_yield() { return; }
                continue;
            }
            0x4118 => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(12); g.set_hl(0x4141);
                g.tick(12);
                g.pc = 0x4139;
                if g.should_yield() { return; }
                continue;
            }
            0x411E => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4122;
                if g.should_yield() { return; }
                continue;
            }
            0x4122 => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(12); g.set_hl(0x4146);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4139;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4128;
                if g.should_yield() { return; }
                continue;
            }
            0x4128 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xCFE4);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(16); g.push16(0x4132); g.pc = 0x132F; return;
            }
            0x4132 => {
                g.tick(12); g.a = g.read8(0xD0BF);
                g.tick(12); g.write8(0xD006, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x4139;
                if g.should_yield() { return; }
            }
            0x4139 => {
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x413D); g.pc = 0x371B; return;
            }
            0x413D => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x414B => {
                g.tick(12); g.set_hl(0x43F9);
                g.tick(12); g.set_de(0xD157);
                g.tick(16); g.push16(0x4154); g.pc = 0x43F3; return;
            }
            0x4154 => {
                g.tick(12); g.set_hl(0x4400);
                g.tick(12); g.set_de(0xD349);
                g.tick(16); g.push16(0x415D); g.pc = 0x43F3; return;
            }
            0x415D => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(12); g.write8(0xD357, g.a);
                g.tick(12); g.set_hl(0xD731);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x1F;
                g.tick(12); g.write8(0xC0EF, g.a);
                g.tick(12); g.write8(0xC0F0, g.a);
                g.pc = 0x4171;
                if g.should_yield() { return; }
            }
            0x4171 => {
                g.tick(16); g.push16(0x4174); g.pc = 0x3DF2; return;
            }
            0x4174 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFD7, g.a);
                g.tick(8); g.write8(0xFFAE, g.a);
                g.tick(8); g.a = 0x40;
                g.tick(8); g.write8(0xFFAF, g.a);
                g.tick(8); g.a = 0x90;
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(16); g.push16(0x4188); g.pc = 0x16DD; return;
            }
            0x4188 => {
                g.tick(16); g.push16(0x418B); g.pc = 0x0061; return;
            }
            0x418B => {
                g.tick(16); g.push16(0x418E); g.pc = 0x3683; return;
            }
            0x418E => {
                g.tick(12); g.set_hl(0x4C48);
                g.tick(12); g.set_de(0x8E00);
                g.tick(12); g.set_bc(0x0050);
                g.tick(8); g.a = 0x04;
                g.tick(16); g.push16(0x419C); g.pc = 0x009D; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_419c(g: &mut Gb) {
    loop {
        match g.pc {
            0x419C => {
                g.tick(12); g.set_hl(0x4E08);
                g.tick(12); g.set_de(0x8EE0);
                g.tick(12); g.set_bc(0x0010);
                g.tick(8); g.a = 0x04;
                g.tick(16); g.push16(0x41AA); g.pc = 0x009D; return;
            }
            0x41AA => {
                g.tick(12); g.set_hl(0x4D78);
                g.tick(12); g.set_de(0x8E50);
                g.tick(12); g.set_bc(0x0090);
                g.tick(8); g.a = 0x04;
                g.tick(16); g.push16(0x41B8); g.pc = 0x009D; return;
            }
            0x41B8 => {
                g.tick(12); g.set_hl(0x453F);
                g.tick(8); g.b = 0x3D;
                g.tick(16); g.push16(0x41C0); g.pc = 0x3E84; return;
            }
            0x41BE => {
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(8); g.a = 0x21;
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(12); g.set_bc(0x0800);
                g.tick(8); g.a = 0x7F;
                g.tick(16); g.push16(0x41CB); g.pc = 0x166E; return;
            }
            0x41C0 => {
                g.tick(12); g.set_hl(0x9800);
                g.tick(12); g.set_bc(0x0800);
                g.tick(8); g.a = 0x7F;
                g.tick(16); g.push16(0x41CB); g.pc = 0x166E; return;
            }
            0x41CB => {
                g.tick(12); g.set_hl(0x4578);
                g.tick(8); g.b = 0x3D;
                g.tick(16); g.push16(0x41D3); g.pc = 0x3E84; return;
            }
            0x41D3 => {
                g.tick(16); g.push16(0x41D6); g.pc = 0x4418; return;
            }
            0x41D6 => {
                g.tick(16); g.push16(0x41D9); g.pc = 0x4241; return;
            }
            0x41D9 => {
                g.tick(16); g.push16(0x41DC); g.pc = 0x36EC; return;
            }
            0x41DC => {
                g.tick(16); g.push16(0x41DF); g.pc = 0x36F8; return;
            }
            0x41DF => {
                g.tick(16); g.push16(0x41E2); g.pc = 0x007B; return;
            }
            0x41E2 => {
                g.tick(12); g.set_hl(0x459A);
                g.tick(8); g.b = 0x3D;
                g.tick(16); g.push16(0x41EA); g.pc = 0x3E84; return;
            }
            0x41EA => {
                g.tick(8); g.a = 0x9B;
                g.tick(16); g.push16(0x41EF); g.pc = 0x4332; return;
            }
            0x41EF => {
                g.tick(16); g.push16(0x41F2); g.pc = 0x370F; return;
            }
            0x41F2 => {
                g.tick(8); g.a = 0x40;
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(16); g.push16(0x41F9); g.pc = 0x36F8; return;
            }
            0x41F9 => {
                g.tick(8); g.a = 0x98;
                g.tick(16); g.push16(0x41FE); g.pc = 0x4332; return;
            }
            0x41FE => {
                g.tick(8); g.b = 0x06;
                g.tick(16); g.push16(0x4203); g.pc = 0x3E05; return;
            }
            0x4203 => {
                g.tick(16); g.push16(0x4206); g.pc = 0x3DE0; return;
            }
            0x4206 => {
                g.tick(8); g.a = 0xE0;
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(16); g.push16(0x420D); g.pc = 0x3040; return;
            }
            0x420D => {
                g.tick(12); g.set_bc(0xFFAF);
                g.tick(12); g.set_hl(0x4228);
                g.pc = 0x4213;
                if g.should_yield() { return; }
            }
            0x4213 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4260;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4217;
                if g.should_yield() { return; }
                continue;
            }
            0x4217 => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.alu_cp(0xFD);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4221;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x421C;
                if g.should_yield() { return; }
                continue;
            }
            0x421C => {
                g.tick(8); g.a = 0xBC;
                g.tick(16); g.push16(0x4221); g.pc = 0x2238; return;
            }
            0x4221 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(16); g.push16(0x4226); g.pc = 0x4237; return;
            }
            0x4226 => {
                g.tick(12);
                g.pc = 0x4213;
                if g.should_yield() { return; }
                continue;
            }
            0x4237 => {
                g.tick(16); g.push16(0x423A); g.pc = 0x1E64; return;
            }
            0x423A => {
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4237;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4240;
                if g.should_yield() { return; }
                continue;
            }
            0x4240 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4241 => {
                g.tick(12); g.set_hl(0xC4F6);
                g.tick(12); g.set_de(0x424F);
                g.pc = 0x4247;
                if g.should_yield() { return; }
            }
            0x4247 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x424C;
                if g.should_yield() { return; }
                continue;
            }
            0x424C => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12);
                g.pc = 0x4247;
                if g.should_yield() { return; }
                continue;
            }
            0x4260 => {
                g.tick(16); g.push16(0x4263); g.pc = 0x371B; return;
            }
            0x4263 => {
                g.tick(8); g.c = 0x24;
                g.tick(16); g.push16(0x4268); g.pc = 0x372F; return;
            }
            0x4268 => {
                g.tick(8); g.a = 0xBD;
                g.tick(16); g.push16(0x426D); g.pc = 0x2238; return;
            }
            0x426D => {
                g.tick(12); g.set_hl(0x4585);
                g.tick(8); g.b = 0x3D;
                g.tick(16); g.push16(0x4275); g.pc = 0x3E84; return;
            }
            0x4275 => {
                g.tick(8); g.a = 0x90;
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(16); g.push16(0x427C); g.pc = 0x3DDB; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_427b(g: &mut Gb) {
    loop {
        match g.pc {
            0x427B => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.pc = 0x427C;
                if g.should_yield() { return; }
            }
            0x427C => {
                g.tick(8); g.e = 0x00;
                g.tick(16); g.push16(0x4281); g.pc = 0x4387; return;
            }
            0x4281 => {
                g.tick(16); g.push16(0x4284); g.pc = 0x373E; return;
            }
            0x4284 => {
                g.tick(16); g.push16(0x4287); g.pc = 0x2233; return;
            }
            0x4287 => {
                g.tick(8); g.a = 0xC3;
                g.tick(12); g.write8(0xC0EE, g.a);
                g.tick(16); g.push16(0x428F); g.pc = 0x2238; return;
            }
            0x428F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC5B, g.a);
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(12); g.write8(0xCD3E, g.a);
                g.tick(12); g.write8(0xCD3F, g.a);
                g.tick(12); g.write8(0xCD40, g.a);
                g.tick(8); g.a = 0x0F;
                g.tick(12); g.write8(0xCD41, g.a);
                g.pc = 0x42A4;
                if g.should_yield() { return; }
            }
            0x42A4 => {
                g.tick(16); g.push16(0x42A7); g.pc = 0x4405; return;
            }
            0x42A7 => {
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x431B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x42AA;
                if g.should_yield() { return; }
                continue;
            }
            0x42AA => {
                g.tick(16); g.push16(0x42AD); g.pc = 0x1E64; return;
            }
            0x42AD => {
                g.tick(16); g.push16(0x42B0); g.pc = 0x381E; return;
            }
            0x42B0 => {
                g.tick(8); g.a = g.read8(0xFFB4);
                g.tick(8); g.alu_cp(0x46);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x42BF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x42B6;
                if g.should_yield() { return; }
                continue;
            }
            0x42B6 => {
                g.tick(8); g.alu_and(0x09);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x42BF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x42BA;
                if g.should_yield() { return; }
                continue;
            }
            0x42BA => {
                g.tick(16); g.push16(0x42BD); g.pc = 0x4390; return;
            }
            0x42BD => {
                g.tick(12);
                g.pc = 0x42A4;
                if g.should_yield() { return; }
                continue;
            }
            0x42BF => {
                g.tick(8); g.e = 0x0A;
                g.tick(16); g.push16(0x42C4); g.pc = 0x4387; return;
            }
            0x42C4 => {
                g.tick(16); g.push16(0x42C7); g.pc = 0x3DD8; return;
            }
            0x42C7 => {
                g.tick(16); g.push16(0x42CA); g.pc = 0x0082; return;
            }
            0x42CA => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x42D3); g.pc = 0x16DD; return;
            }
            0x42D3 => {
                g.tick(8); g.a = 0x98;
                g.tick(16); g.push16(0x42D8); g.pc = 0x4332; return;
            }
            0x42D8 => {
                g.tick(8); g.a = 0x9C;
                g.tick(16); g.push16(0x42DD); g.pc = 0x4332; return;
            }
            0x42DD => {
                g.tick(16); g.push16(0x42E0); g.pc = 0x3DDB; return;
            }
            0x42E0 => {
                g.tick(16); g.push16(0x42E3); g.pc = 0x1E6F; return;
            }
            0x42E3 => {
                g.tick(8); g.a = g.read8(0xFFB4);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.alu_and(0x46);
                g.tick(8); g.alu_cp(0x46);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x432A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x42ED;
                if g.should_yield() { return; }
                continue;
            }
            0x42ED => {
                g.tick(16);
                g.pc = 0x5BA6;
                return;
            }
            0x431B => {
                g.tick(12); g.write8(0xCFC6, g.a);
                g.tick(16); g.push16(0x4321); g.pc = 0x2233; return;
            }
            0x4321 => {
                g.tick(12); g.a = g.read8(0xCFC6);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4321;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4327;
                if g.should_yield() { return; }
                continue;
            }
            0x4327 => {
                g.tick(16);
                g.pc = 0x1D10;
                return;
            }
            0x432A => {
                g.tick(8); g.b = 0x07;
                g.tick(12); g.set_hl(0x421E);
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x4332 => {
                g.tick(8); g.write8(0xFFBD, g.a);
                g.tick(16);
                g.pc = 0x3DDB;
                return;
            }
            0x4337 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(16); g.push16(0x433D); g.pc = 0x16DD; return;
            }
            0x433D => {
                g.tick(16); g.push16(0x4340); g.pc = 0x36A3; return;
            }
            0x4340 => {
                g.tick(12); g.set_de(0x4C48);
                g.tick(12); g.set_hl(0x9600);
                g.tick(12); g.set_bc(0x041E);
                g.tick(16); g.push16(0x434C); g.pc = 0x15FE; return;
            }
            0x434C => {
                g.tick(12); g.set_hl(0xC42E);
                g.tick(12); g.set_de(0x4355);
                g.tick(16);
                g.pc = 0x1723;
                return;
            }
            0x4387 => {
                g.tick(12); g.set_hl(0x4000);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x438F); g.pc = 0x3E84; return;
            }
            0x438F => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4390 => {
                g.tick(16); g.push16(0x4393); g.pc = 0x43DE; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_4393(g: &mut Gb) {
    loop {
        match g.pc {
            0x4393 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0x43A2);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); g.pc = g.hl(); return;
            }
            0x43BA => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD3D, g.a);
                g.pc = 0x43BE;
                if g.should_yield() { return; }
            }
            0x43BE => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x43BF => {
                g.tick(8); g.e = 0x00;
                g.tick(12);
                g.pc = 0x43C9;
                if g.should_yield() { return; }
                continue;
            }
            0x43C3 => {
                g.tick(8); g.e = 0x04;
                g.tick(12);
                g.pc = 0x43C9;
                if g.should_yield() { return; }
                continue;
            }
            0x43C7 => {
                g.tick(8); g.e = 0x08;
                g.pc = 0x43C9;
                if g.should_yield() { return; }
            }
            0x43C9 => {
                g.tick(12); g.set_hl(0xC302);
                g.tick(8); g.c = 0x08;
                g.pc = 0x43CE;
                if g.should_yield() { return; }
            }
            0x43CE => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0xF3);
                g.tick(4); let v_t = g.e; g.alu_or(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x43CE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x43D9;
                if g.should_yield() { return; }
                continue;
            }
            0x43D9 => {
                g.tick(12); g.set_hl(0xCD3D);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x43DE => {
                g.tick(12); g.set_hl(0xCD3E);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x43ED;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x43E6;
                if g.should_yield() { return; }
                continue;
            }
            0x43E6 => {
                g.tick(8); g.alu_cp(0x80);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x43ED;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x43EA;
                if g.should_yield() { return; }
                continue;
            }
            0x43EA => {
                g.tick(8); g.alu_cp(0x90);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x43ED;
                if g.should_yield() { return; }
                continue;
            }
            0x43ED => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x43F3 => {
                g.tick(12); g.set_bc(0x000B);
                g.tick(16);
                g.pc = 0x00B1;
                return;
            }
            0x4405 => {
                g.tick(12); g.set_hl(0xCD3F);
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.alu_cp(0x0C);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4416;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4411;
                if g.should_yield() { return; }
                continue;
            }
            0x4411 => {
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4416 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4418 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x441C); g.pc = 0x3E99; return;
            }
            0x441C => {
                g.tick(12); g.set_hl(0xA000);
                g.tick(12); g.set_bc(0x0020);
                g.tick(8); g.a = 0xAA;
                g.tick(16); g.push16(0x4427); g.pc = 0x166E; return;
            }
            0x4427 => {
                g.tick(16); g.push16(0x442A); g.pc = 0x3EA9; return;
            }
            0x442A => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x442B => {
                g.tick(12); g.a = g.read8(0xDA5E);
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(12); g.a = g.read8(0xCC49);
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x443F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4438;
                if g.should_yield() { return; }
                continue;
            }
            0x4438 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(16); g.push16(0x443F); g.pc = 0x4478; return;
            }
            0x443F => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(16); g.push16(0x4448); g.pc = 0x132F; return;
            }
            0x4448 => {
                g.tick(12); g.set_hl(0xD16A);
                g.tick(12); g.set_bc(0x002C);
                g.tick(12); g.a = g.read8(0xCC49);
                g.tick(8); g.alu_cp(0x01);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4469;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4455;
                if g.should_yield() { return; }
                continue;
            }
            0x4455 => {
                g.tick(12); g.set_hl(0xD8A3);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4469;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x445A;
                if g.should_yield() { return; }
                continue;
            }
            0x445A => {
                g.tick(8); g.alu_cp(0x02);
                g.tick(12); g.set_hl(0xDA95);
                g.tick(12); g.set_bc(0x0021);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4469;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4464;
                if g.should_yield() { return; }
                continue;
            }
            0x4464 => {
                g.tick(12); g.set_hl(0xDA5E);
                g.tick(12);
                g.pc = 0x446F;
                if g.should_yield() { return; }
                continue;
            }
            0x4469 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(16); g.push16(0x446F); g.pc = 0x3A74; return;
            }
            0x446F => {
                g.tick(12); g.set_de(0xCF97);
                g.tick(12); g.set_bc(0x002C);
                g.tick(16);
                g.pc = 0x00B1;
                return;
            }
            0x4478 => {
                g.tick(12); g.set_hl(0xD163);
                g.tick(12); g.a = g.read8(0xCC49);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x448C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4481;
                if g.should_yield() { return; }
                continue;
            }
            0x4481 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4489;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4484;
                if g.should_yield() { return; }
                continue;
            }
            0x4484 => {
                g.tick(12); g.set_hl(0xDA80);
                g.tick(12);
                g.pc = 0x448C;
                if g.should_yield() { return; }
                continue;
            }
            0x4489 => {
                g.tick(12); g.set_hl(0xD89C);
                g.pc = 0x448C;
                if g.should_yield() { return; }
            }
            0x448C => {
                g.tick(8); g.d = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xCF90, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4611 => {
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sbc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_sub(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.l; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.pc = 0x4726;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_4726(g: &mut Gb) {
    loop {
        match g.pc {
            0x4726 => {
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.pc = 0x472A;
                if g.should_yield() { return; }
            }
            0x472A => {
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.alu_sub(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(8); g.alu_and(0xE6);
                g.tick(8); g.alu_and(0xE6);
                g.tick(8); g.alu_and(0x50);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.l; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_sub(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_sub(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x50);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_sub(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x92);
                g.tick(16); g.sp = g.alu_add_sp(0x93);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_sub(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_sub(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_sub(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_sub(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_cp(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x80);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_sub(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_sub(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(12); let v_w = g.alu_add_sp(0x85); g.set_hl(v_w);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(8); g.push16(0x48F5); g.pc = 0x0030; return;
            }
            0x48F5 => {
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(8); g.push16(0x48F8); g.pc = 0x0030; return;
            }
            0x48F8 => {
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(12); let v_w = g.alu_add_sp(0x85); g.set_hl(v_w);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(8); g.sp = g.hl();
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(12); g.a = g.read8(0x5085);
                g.tick(4); if !g.ime { g.ime_delay = 1; }
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.pc = 0x4905; if g.should_yield() { return; }
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.pc = 0x4906;
                return;
            }
            0x499B => {
                g.tick(12); g.a = g.read8(0xCFCA);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x49AA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x49A1;
                if g.should_yield() { return; }
                continue;
            }
            0x49A1 => {
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x49A4;
                if g.should_yield() { return; }
                continue;
            }
            0x49A4 => {
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(16);
                g.pc = 0x008D;
                return;
            }
            0x49AA => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF90, g.a);
                g.pc = 0x49AD;
                if g.should_yield() { return; }
            }
            0x49AD => {
                g.tick(8); g.write8(0xFF8F, g.a);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0xC1;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4A38;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x49B7;
                if g.should_yield() { return; }
                continue;
            }
            0x49B7 => {
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(12); g.write8(0xD5CC, g.a);
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x49C6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x49C1;
                if g.should_yield() { return; }
                continue;
            }
            0x49C1 => {
                g.tick(16); g.push16(0x49C4); g.pc = 0x4A5F; return;
            }
            0x49C4 => {
                g.tick(12);
                g.pc = 0x4A38;
                if g.should_yield() { return; }
                continue;
            }
            0x49C6 => {
                g.tick(8); g.alu_cp(0xA0);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x49CE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x49CA;
                if g.should_yield() { return; }
                continue;
            }
            0x49CA => {
                g.tick(8); g.a = 0x00;
                g.tick(12);
                g.pc = 0x49D0;
                if g.should_yield() { return; }
                continue;
            }
            0x49CE => {
                g.tick(8); g.alu_and(0x0F);
                g.pc = 0x49D0;
                if g.should_yield() { return; }
            }
            0x49D0 => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0x4000);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.alu_add(0x05);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_and(0x80);
                g.tick(8); g.write8(0xFF94, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(16); g.push16(0x49EA); g.pc = 0x4A5F; return;
            }
            0x49EA => {
                g.tick(8); g.a = g.read8(0xFF90);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(8); g.alu_cp(0xA0);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x49F3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x49F1;
                if g.should_yield() { return; }
                continue;
            }
            0x49F1 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4A41;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x49F3;
                if g.should_yield() { return; }
                continue;
            }
            0x49F3 => {
                g.tick(16); g.push16(0x49F6); g.pc = 0x4A7B; return;
            }
            0x49F6 => {
                g.tick(12); g.write8(0xD5CC, g.a);
                g.tick(8); g.a = g.read8(0xFF90);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0xC3;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x4A00;
                if g.should_yield() { return; }
            }
            0x4A00 => {
                g.tick(8); g.a = g.read8(0xFF92);
                g.tick(8); g.alu_add(0x10);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(8); g.a = g.read8(0xFF91);
                g.tick(8); g.alu_add(0x08);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(12); g.a = g.read8(0xD5CC);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(8); g.alu_cp(0x80);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4A1C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A18;
                if g.should_yield() { return; }
                continue;
            }
            0x4A18 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFFFC);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.pc = 0x4A1C;
                if g.should_yield() { return; }
            }
            0x4A1C => {
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A27;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A24;
                if g.should_yield() { return; }
                continue;
            }
            0x4A24 => {
                g.tick(8); g.a = g.read8(0xFF94);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.pc = 0x4A27;
                if g.should_yield() { return; }
            }
            0x4A27 => {
                g.tick(8); g.alu_and(0xF0);
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A2F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A2D;
                if g.should_yield() { return; }
                continue;
            }
            0x4A2D => {
                g.tick(8); g.alu_or(0x04);
                g.pc = 0x4A2F;
                if g.should_yield() { return; }
            }
            0x4A2F => {
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A00;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A35;
                if g.should_yield() { return; }
                continue;
            }
            0x4A35 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.write8(0xFF90, g.a);
                g.pc = 0x4A38;
                if g.should_yield() { return; }
            }
            0x4A38 => {
                g.tick(8); g.a = g.read8(0xFF8F);
                g.tick(8); g.alu_add(0x10);
                g.tick(8); g.alu_cp(0x00);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x49AD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x4A41;
                if g.should_yield() { return; }
                continue;
            }
            0x4A41 => {
                g.tick(12); g.a = g.read8(0xD735);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                g.tick(8); g.c = 0xA0;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A4C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A4A;
                if g.should_yield() { return; }
                continue;
            }
            0x4A4A => {
                g.tick(8); g.c = 0x90;
                g.pc = 0x4A4C;
                if g.should_yield() { return; }
            }
            0x4A4C => {
                g.tick(8); g.a = g.read8(0xFF90);
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4A50;
                if g.should_yield() { return; }
                continue;
            }
            0x4A50 => {
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.h = 0xC3;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.set_de(0x0004);
                g.tick(8); g.b = 0xA0;
                g.pc = 0x4A59;
                if g.should_yield() { return; }
            }
            0x4A59 => {
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.l; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A59;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A5E;
                if g.should_yield() { return; }
                continue;
            }
            0x4A5E => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4A5F => {
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.write8(0xFF92, g.a);
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.write8(0xFF91, g.a);
                g.tick(8); g.a = 0x04;
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.a = g.read8(0xFF92);
                g.tick(8); g.alu_add(0x04);
                g.tick(8); g.alu_and(0xF0);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(8); g.a = g.read8(0xFF91);
                g.tick(8); g.alu_and(0xF0);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_4a7b(g: &mut Gb) {
    loop {
        match g.pc {
            0x4A7B => {
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.a = g.read8(0xD5CC);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x0F);
                g.tick(8); g.alu_cp(0x0B);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A8B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A87;
                if g.should_yield() { return; }
                continue;
            }
            0x4A87 => {
                g.tick(8); g.a = 0x7C;
                g.tick(12);
                g.pc = 0x4A90;
                if g.should_yield() { return; }
                continue;
            }
            0x4A8B => {
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.pc = 0x4A90;
                if g.should_yield() { return; }
            }
            0x4A90 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4A92 => {
                g.tick(8); g.c = 0x80;
                g.tick(8); g.b = 0x0A;
                g.tick(12); g.set_hl(0x4AA0);
                g.pc = 0x4A99;
                if g.should_yield() { return; }
            }
            0x4A99 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(0xFF00 | (g.c as u16), g.a);
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A99;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A9F;
                if g.should_yield() { return; }
                continue;
            }
            0x4A9F => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4AAA => {
                g.tick(12); g.set_hl(0xD52F);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.pc = 0x4AB0;
                if g.should_yield() { return; }
            }
            0x4AB0 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4ABA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4AB5;
                if g.should_yield() { return; }
                continue;
            }
            0x4AB5 => {
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4AB0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4AB8;
                if g.should_yield() { return; }
                continue;
            }
            0x4AB8 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4ABA => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4B89 => {
                g.tick(12); g.set_hl(0xC46B);
                g.tick(12); g.set_bc(0x010B);
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4B9A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B95;
                if g.should_yield() { return; }
                continue;
            }
            0x4B95 => {
                g.tick(16); g.push16(0x4B98); g.pc = 0x16F0; return;
            }
            0x4B98 => {
                g.tick(12);
                g.pc = 0x4B9D;
                if g.should_yield() { return; }
                continue;
            }
            0x4B9A => {
                g.tick(16); g.push16(0x4B9D); g.pc = 0x5B67; return;
            }
            0x4B9D => {
                g.tick(12); g.set_hl(0xC480);
                g.tick(12); g.set_de(0x4BAB);
                g.tick(16); g.push16(0x4BA6); g.pc = 0x1723; return;
            }
            0x4BA6 => {
                g.tick(8); g.c = 0x32;
                g.tick(16);
                g.pc = 0x372F;
                return;
            }
            0x4BB7 => {
                g.tick(8); g.h = 0xC1;
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.tick(8); g.a = 0x0E;
                g.pc = 0x4BBC;
                if g.should_yield() { return; }
            }
            0x4BBC => {
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.alu_sub(0x0E);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.write8(0xFFDA, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4BCF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4BC6;
                if g.should_yield() { return; }
                continue;
            }
            0x4BC6 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x4BCC); g.pc = 0x4BD7; return;
            }
            0x4BCC => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x4BCF;
                if g.should_yield() { return; }
            }
            0x4BCF => {
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(8); g.alu_add(0x10);
                g.tick(8); g.alu_cp(0x0E);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4BBC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4BD6;
                if g.should_yield() { return; }
                continue;
            }
            0x4BD6 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4BD7 => {
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4DA5;
                    return;
                }
                g.tick(12);
                g.pc = 0x4BDD;
                if g.should_yield() { return; }
                continue;
            }
            0x4BDD => {
                g.tick(8); g.alu_cp(0xF0);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x1552;
                    return;
                }
                g.tick(12);
                g.pc = 0x4BE2;
                if g.should_yield() { return; }
                continue;
            }
            0x4BE2 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF93, g.a);
                g.tick(12); g.a = g.read8(0xCF17);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4BF4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4BF1;
                if g.should_yield() { return; }
                continue;
            }
            0x4BF1 => {
                g.tick(16);
                g.pc = 0x5199;
                return;
            }
            0x4BF4 => {
                g.tick(16);
                g.pc = 0x4E3E;
                return;
            }
            0x4BF7 => {
                g.tick(8); g.h = 0xC1;
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4BFF;
                if g.should_yield() { return; }
                continue;
            }
            0x4BFF => {
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(8); g.alu_add(0x03);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(16); g.push16(0x4C07); g.pc = 0x4D22; return;
            }
            0x4C07 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(8); g.alu_and(0xF0);
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(8); g.write8(0xFF90, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(16); g.push16(0x4C14); g.pc = 0x4D22; return;
            }
            0x4C14 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(8); g.alu_and(0xF0);
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(8); g.write8(0xFF91, g.a);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(8); g.alu_add(0x07);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.a = g.read8(0xFF91);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.a = g.read8(0xFF90);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x4C29;
                if g.should_yield() { return; }
            }
            0x4C29 => {
                g.tick(8); g.write8(0xFF8F, g.a);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(4); let v_t = g.e; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4D01;
                    return;
                }
                g.tick(12);
                g.pc = 0x4C34;
                if g.should_yield() { return; }
                continue;
            }
            0x4C34 => {
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4D01;
                    return;
                }
                g.tick(12);
                g.pc = 0x4C3A;
                if g.should_yield() { return; }
                continue;
            }
            0x4C3A => {
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4D01;
                    return;
                }
                g.tick(12);
                g.pc = 0x4C41;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_4c41(g: &mut Gb) {
    loop {
        match g.pc {
            0x4C41 => {
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8); g.alu_add(0x0A);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(16); g.push16(0x4C4B); g.pc = 0x4D22; return;
            }
            0x4C4B => {
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(8); g.alu_and(0xF0);
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4C58;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C56;
                if g.should_yield() { return; }
                continue;
            }
            0x4C56 => {
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.pc = 0x4C58;
                if g.should_yield() { return; }
            }
            0x4C58 => {
                g.tick(8); g.write8(0xFF90, g.a);
                g.tick(8); g.push16(g.af());
                g.tick(8);
                let v_r = g.cb_rl(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(8);
                let v_r = g.cb_rl(g.c); g.c = v_r;
                g.tick(8); g.b = 0x07;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x0F);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4C6A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C68;
                if g.should_yield() { return; }
                continue;
            }
            0x4C68 => {
                g.tick(8); g.b = 0x09;
                g.pc = 0x4C6A;
                if g.should_yield() { return; }
            }
            0x4C6A => {
                g.tick(8); g.a = g.read8(0xFF90);
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(8); g.write8(0xFF92, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.write8(0xFF90, g.a);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4C85;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C74;
                if g.should_yield() { return; }
                continue;
            }
            0x4C74 => {
                g.tick(8); g.b = 0x07;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4C7E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C7C;
                if g.should_yield() { return; }
                continue;
            }
            0x4C7C => {
                g.tick(8); g.b = 0x09;
                g.pc = 0x4C7E;
                if g.should_yield() { return; }
            }
            0x4C7E => {
                g.tick(8); g.a = g.read8(0xFF92);
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4C85;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C83;
                if g.should_yield() { return; }
                continue;
            }
            0x4C83 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4D01;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C85;
                if g.should_yield() { return; }
                continue;
            }
            0x4C85 => {
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x4C8C); g.pc = 0x4D22; return;
            }
            0x4C8C => {
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(8); g.alu_and(0xF0);
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4C98;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C96;
                if g.should_yield() { return; }
                continue;
            }
            0x4C96 => {
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.pc = 0x4C98;
                if g.should_yield() { return; }
            }
            0x4C98 => {
                g.tick(8); g.write8(0xFF91, g.a);
                g.tick(8); g.push16(g.af());
                g.tick(8);
                let v_r = g.cb_rl(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(8);
                let v_r = g.cb_rl(g.c); g.c = v_r;
                g.tick(8); g.b = 0x07;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x0F);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4CAA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CA8;
                if g.should_yield() { return; }
                continue;
            }
            0x4CA8 => {
                g.tick(8); g.b = 0x09;
                g.pc = 0x4CAA;
                if g.should_yield() { return; }
            }
            0x4CAA => {
                g.tick(8); g.a = g.read8(0xFF91);
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(8); g.write8(0xFF92, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.write8(0xFF91, g.a);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4CC5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CB4;
                if g.should_yield() { return; }
                continue;
            }
            0x4CB4 => {
                g.tick(8); g.b = 0x07;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4CBE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CBC;
                if g.should_yield() { return; }
                continue;
            }
            0x4CBC => {
                g.tick(8); g.b = 0x09;
                g.pc = 0x4CBE;
                if g.should_yield() { return; }
            }
            0x4CBE => {
                g.tick(8); g.a = g.read8(0xFF92);
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4CC5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CC3;
                if g.should_yield() { return; }
                continue;
            }
            0x4CC3 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4D01;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CC5;
                if g.should_yield() { return; }
                continue;
            }
            0x4CC5 => {
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(8); g.alu_and(0xF0);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4CD9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CCA;
                if g.should_yield() { return; }
                continue;
            }
            0x4CCA => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD433, g.a);
                g.tick(8); g.a = g.read8(0xFF8F);
                g.tick(8); g.alu_cp(0x0F);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4CD9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CD4;
                if g.should_yield() { return; }
                continue;
            }
            0x4CD4 => {
                g.tick(16); g.push16(0x4CD7); g.pc = 0x4D0A; return;
            }
            0x4CD7 => {
                g.tick(12);
                g.pc = 0x4CEF;
                if g.should_yield() { return; }
                continue;
            }
            0x4CD9 => {
                g.tick(8); g.a = g.read8(0xFF91);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF90);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4CE6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CE2;
                if g.should_yield() { return; }
                continue;
            }
            0x4CE2 => {
                g.tick(8); g.b = 0x0C;
                g.tick(12);
                g.pc = 0x4CE8;
                if g.should_yield() { return; }
                continue;
            }
            0x4CE6 => {
                g.tick(8); g.b = 0x03;
                g.pc = 0x4CE8;
                if g.should_yield() { return; }
            }
            0x4CE8 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.pc = 0x4CEF;
                if g.should_yield() { return; }
            }
            0x4CEF => {
                g.tick(8); g.a = g.read8(0xFF8F);
                g.tick(12); g.set_de(0x4D35);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4CFA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CF9;
                if g.should_yield() { return; }
                continue;
            }
            0x4CF9 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x4CFA;
                if g.should_yield() { return; }
            }
            0x4CFA => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x4D01;
                if g.should_yield() { return; }
            }
            0x4D01 => {
                g.tick(8); g.a = g.read8(0xFF8F);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.alu_cp(0x10);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4C29;
                    return;
                }
                g.tick(12);
                g.pc = 0x4D09;
                if g.should_yield() { return; }
                continue;
            }
            0x4D09 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4D0A => {
                g.tick(8); g.a = g.read8(0xFF91);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF90);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4D17;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4D13;
                if g.should_yield() { return; }
                continue;
            }
            0x4D13 => {
                g.tick(8); g.b = 0x0C;
                g.tick(12);
                g.pc = 0x4D19;
                return;
            }
            0x4D17 => {
                g.tick(8); g.b = 0x03;
                g.pc = 0x4D19;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_01_4d19(g: &mut Gb) {
    loop {
        match g.pc {
            0x4D19 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                g.tick(12); g.write8(0xD433, g.a);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4D22 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.b = 0x00;
                g.tick(8); g.c = 0x00;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4D34;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4D29;
                if g.should_yield() { return; }
                continue;
            }
            0x4D29 => {
                g.tick(8); g.c = 0x09;
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4D33;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4D2F;
                if g.should_yield() { return; }
                continue;
            }
            0x4D2F => {
                g.tick(8); g.c = 0x07;
                g.tick(8); g.a = 0x00;
                g.pc = 0x4D33;
                if g.should_yield() { return; }
            }
            0x4D33 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x4D34;
                if g.should_yield() { return; }
            }
            0x4D34 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4D55 => {
                g.tick(16); g.push16(0x4D58); g.pc = 0x3C29; return;
            }
            0x4D58 => {
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.set_hl(0xD5CD);
                g.pc = 0x4D5E;
                if g.should_yield() { return; }
            }
            0x4D5E => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4D62;
                if g.should_yield() { return; }
                continue;
            }
            0x4D62 => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4D68;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4D65;
                if g.should_yield() { return; }
                continue;
            }
            0x4D65 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x4D5E;
                if g.should_yield() { return; }
                continue;
            }
            0x4D68 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFFDB, g.a);
                g.tick(12); g.set_hl(0xD503);
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.c = 0x01;
                g.tick(16); g.push16(0x4D7D); g.pc = 0x3E3F; return;
            }
            0x4D7D => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4D93;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4D7F;
                if g.should_yield() { return; }
                continue;
            }
            0x4D7F => {
                g.tick(8); g.a = g.read8(0xFFDB);
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x4D89); g.pc = 0x3EB4; return;
            }
            0x4D89 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCC3C, g.a);
                g.tick(12); g.set_hl(0x4D9A);
                g.tick(12);
                g.pc = 0x4D96;
                if g.should_yield() { return; }
                continue;
            }
            0x4D93 => {
                g.tick(12); g.set_hl(0x4DA0);
                g.pc = 0x4D96;
                if g.should_yield() { return; }
            }
            0x4D96 => {
                g.tick(16); g.push16(0x4D99); g.pc = 0x3C36; return;
            }
            0x4D99 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4DA5 => {
                g.tick(12); g.a = g.read8(0xC200);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4DB5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4DAB;
                if g.should_yield() { return; }
                continue;
            }
            0x4DAB => {
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4DBE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4DAF;
                if g.should_yield() { return; }
                continue;
            }
            0x4DAF => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xC200, g.a);
                g.tick(12);
                g.pc = 0x4DBE;
                if g.should_yield() { return; }
                continue;
            }
            0x4DB5 => {
                g.tick(12); g.a = g.read8(0xC45C);
                g.pc = 0x4DB8;
                if g.should_yield() { return; }
            }
            0x4DB8 => {
                g.tick(8); g.write8(0xFF93, g.a);
                g.tick(8); g.alu_cp(0x60);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4DC4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4DBE;
                if g.should_yield() { return; }
                continue;
            }
            0x4DBE => {
                g.tick(8); g.a = 0xFF;
                g.pc = 0x4DC0;
                if g.should_yield() { return; }
            }
            0x4DC0 => {
                g.tick(12); g.write8(0xC102, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4DC4 => {
                g.tick(12); g.a = g.read8(0xCFCA);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(16); g.push16(0x4DD0); g.pc = 0x4BF7; return;
            }
            0x4DD0 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(8); g.h = 0xC1;
                g.tick(12); g.a = g.read8(0xCFC4);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E14;
                    return;
                }
                g.tick(8);
                g.pc = 0x4DDC;
                if g.should_yield() { return; }
                continue;
            }
            0x4DDC => {
                g.tick(12); g.a = g.read8(0xD527);
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4DE6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4DE3;
                if g.should_yield() { return; }
                continue;
            }
            0x4DE3 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12);
                g.pc = 0x4DFE;
                if g.should_yield() { return; }
                continue;
            }
            0x4DE6 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4DEE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4DEA;
                if g.should_yield() { return; }
                continue;
            }
            0x4DEA => {
                g.tick(8); g.a = 0x04;
                g.tick(12);
                g.pc = 0x4DFE;
                if g.should_yield() { return; }
                continue;
            }
            0x4DEE => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4DF6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4DF2;
                if g.should_yield() { return; }
                continue;
            }
            0x4DF2 => {
                g.tick(8); g.a = 0x08;
                g.tick(12);
                g.pc = 0x4DFE;
                if g.should_yield() { return; }
                continue;
            }
            0x4DF6 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E08;
                    return;
                }
                g.tick(8);
                g.pc = 0x4DFA;
                if g.should_yield() { return; }
                continue;
            }
            0x4DFA => {
                g.tick(8); g.a = 0x0C;
                g.tick(12);
                g.pc = 0x4DFE;
                if g.should_yield() { return; }
                continue;
            }
            0x4DFE => {
                g.tick(12); g.write8(0xC109, g.a);
                g.tick(12); g.a = g.read8(0xCFC3);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E14;
                    return;
                }
                g.tick(8);
                g.pc = 0x4E08;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

