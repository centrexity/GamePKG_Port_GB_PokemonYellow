// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x1C (part 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_1c_4979(g: &mut Gb) {
    loop {
        match g.pc {
            0x4979 => {
                g.tick(8); g.a = g.read8(0xFF49);
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(4); g.op_rra();
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(4); g.op_rra();
                g.tick(8); g.write8(0xFF49, g.a);
                g.tick(16); g.push16(0x4986); g.pc = 0x3061; return;
            }
            0x4986 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4974;
                    return;
                }
                g.tick(8);
                g.pc = 0x498A;
                if g.should_yield() { return; }
                continue;
            }
            0x498A => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x4991); g.pc = 0x3DDB; return;
            }
            0x4991 => {
                g.tick(16);
                g.pc = 0x0082;
                return;
            }
            0x4994 => {
                g.tick(12); g.set_de(0x9000);
                g.tick(12); g.set_hl(0x8000);
                g.tick(12); g.set_bc(0x0031);
                g.tick(16); g.push16(0x49A0); g.pc = 0x15FE; return;
            }
            0x49A0 => {
                g.tick(8); g.a = 0x10;
                g.tick(12); g.write8(0xD081, g.a);
                g.tick(8); g.a = 0x70;
                g.tick(12); g.write8(0xD080, g.a);
                g.tick(12); g.set_hl(0xC300);
                g.tick(12); g.set_bc(0x0606);
                g.tick(8); g.d = 0x08;
                g.pc = 0x49B2;
                if g.should_yield() { return; }
            }
            0x49B2 => {
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.a = g.read8(0xD081);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.pc = 0x49B7;
                if g.should_yield() { return; }
            }
            0x49B7 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.alu_add(0x08);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD080);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x14;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x49B7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x49C9;
                if g.should_yield() { return; }
                continue;
            }
            0x49C9 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(12); g.a = g.read8(0xD080);
                g.tick(8); g.alu_add(0x08);
                g.tick(12); g.write8(0xD080, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x49B2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x49D6;
                if g.should_yield() { return; }
                continue;
            }
            0x49D6 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x49D7 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x49DE); g.pc = 0x3DDB; return;
            }
            0x49DE => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(16); g.push16(0x49E8); g.pc = 0x1E64; return;
            }
            0x49E8 => {
                g.tick(12); g.set_hl(0xC102);
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_de(0x0010);
                g.pc = 0x49F3;
                if g.should_yield() { return; }
            }
            0x49F3 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x49F9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x49F8;
                if g.should_yield() { return; }
                continue;
            }
            0x49F8 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.pc = 0x49F9;
                if g.should_yield() { return; }
            }
            0x49F9 => {
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x49F3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x49FD;
                if g.should_yield() { return; }
                continue;
            }
            0x49FD => {
                g.tick(12); g.set_hl(0xC310);
                g.tick(8); g.c = 0x09;
                g.pc = 0x4A02;
                if g.should_yield() { return; }
            }
            0x4A02 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_t = g.l; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A13;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A08;
                if g.should_yield() { return; }
                continue;
            }
            0x4A08 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_bc(0x0010);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x4A11); g.pc = 0x166E; return;
            }
            0x4A11 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x4A13;
                if g.should_yield() { return; }
            }
            0x4A13 => {
                g.tick(12); g.set_de(0x0010);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A02;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A1A;
                if g.should_yield() { return; }
                continue;
            }
            0x4A1A => {
                g.tick(16); g.push16(0x4A1D); g.pc = 0x3DDB; return;
            }
            0x4A1D => {
                g.tick(16); g.push16(0x4A20); g.pc = 0x4AB7; return;
            }
            0x4A20 => {
                g.tick(12); g.set_bc(0x0000);
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A33;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A2A;
                if g.should_yield() { return; }
                continue;
            }
            0x4A2A => {
                g.tick(16); g.push16(0x4A2D); g.pc = 0x4A4C; return;
            }
            0x4A2D => {
                g.tick(16); g.push16(0x4A30); g.pc = 0x4A59; return;
            }
            0x4A30 => {
                g.tick(16); g.push16(0x4A33); g.pc = 0x4A83; return;
            }
            0x4A33 => {
                g.tick(12); g.set_hl(0x4A3C);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); g.pc = g.hl(); return;
            }
            0x4A4C => {
                g.tick(12); g.a = g.read8(0xD058);
                g.tick(8); g.alu_cp(0xC8);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4A56;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A53;
                if g.should_yield() { return; }
                continue;
            }
            0x4A53 => {
                g.tick(8);
                g.c = g.c & 0xFE;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4A56 => {
                g.tick(8);
                g.c = g.c | 0x01;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4A59 => {
                g.tick(12); g.set_hl(0xD16B);
                g.pc = 0x4A5C;
                if g.should_yield() { return; }
            }
            0x4A5C => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A66;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A60;
                if g.should_yield() { return; }
                continue;
            }
            0x4A60 => {
                g.tick(12); g.set_de(0x002B);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12);
                g.pc = 0x4A5C;
                if g.should_yield() { return; }
                continue;
            }
            0x4A66 => {
                g.tick(12); g.set_de(0x001F);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_add(0x03);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xD126);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4A7C;
                    return;
                }
                g.tick(8);
                g.pc = 0x4A74;
                if g.should_yield() { return; }
                continue;
            }
            0x4A74 => {
                g.tick(8);
                g.c = g.c & 0xFD;
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD47, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1c_4a7c(g: &mut Gb) {
    loop {
        match g.pc {
            0x4A7C => {
                g.tick(8);
                g.c = g.c | 0x02;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD47, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4A83 => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.set_hl(0x4AA9);
                g.pc = 0x4A8A;
                if g.should_yield() { return; }
            }
            0x4A8A => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A95;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A8F;
                if g.should_yield() { return; }
                continue;
            }
            0x4A8F => {
                g.tick(4); let v_t = g.e; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A8A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A92;
                if g.should_yield() { return; }
                continue;
            }
            0x4A92 => {
                g.tick(8);
                g.c = g.c | 0x04;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4A95 => {
                g.tick(12); g.set_hl(0x4AAE);
                g.pc = 0x4A98;
                if g.should_yield() { return; }
            }
            0x4A98 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4AA6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A9D;
                if g.should_yield() { return; }
                continue;
            }
            0x4A9D => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.e; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4A98;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4AA2;
                if g.should_yield() { return; }
                continue;
            }
            0x4AA2 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4A92;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4AA6;
                if g.should_yield() { return; }
                continue;
            }
            0x4AA6 => {
                g.tick(8);
                g.c = g.c & 0xFB;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4AA9 => {
                g.tick(8); g.sp = g.sp.wrapping_add(1);
                g.tick(4);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4AAC;
                if g.should_yield() { return; }
                continue;
            }
            0x4AAC => {
                g.tick(16); g.sp = g.alu_add_sp(0xFF);
                g.pc = 0x4AAE;
                if g.should_yield() { return; }
            }
            0x4AAE => {
                g.tick(8); g.sp = g.sp.wrapping_sub(1);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); g.pc = 0x4AB2; g.do_halt(); return;
            }
            0x4AB2 => {
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.alu_sub(v_t);
                g.tick(8); g.push16(0x4AB5); g.pc = 0x0008; return;
            }
            0x4AB7 => {
                g.tick(12); g.set_hl(0x8FF0);
                g.tick(12); g.set_de(0x4AC3);
                g.tick(12); g.set_bc(0x1C01);
                g.tick(16);
                g.pc = 0x15FE;
                return;
            }
            0x4AD3 => {
                g.tick(8); g.a = 0xFF;
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(8); g.write8(0xFF49, g.a);
                g.tick(16); g.push16(0x4ADE); g.pc = 0x3021; return;
            }
            0x4ADE => {
                g.tick(16); g.push16(0x4AE1); g.pc = 0x3040; return;
            }
            0x4AE1 => {
                g.tick(16); g.push16(0x4AE4); g.pc = 0x3061; return;
            }
            0x4AE4 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4AE5 => {
                g.tick(12); g.a = g.read8(0xCD47);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4AF0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4AEB;
                if g.should_yield() { return; }
                continue;
            }
            0x4AEB => {
                g.tick(16); g.push16(0x4AEE); g.pc = 0x4B1D; return;
            }
            0x4AEE => {
                g.tick(12);
                g.pc = 0x4B12;
                if g.should_yield() { return; }
                continue;
            }
            0x4AF0 => {
                g.tick(12); g.set_hl(0xC472);
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xD09A, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xD099, g.a);
                g.tick(8); g.b = 0x78;
                g.pc = 0x4B02;
                if g.should_yield() { return; }
            }
            0x4B02 => {
                g.tick(8); g.c = 0x03;
                g.pc = 0x4B04;
                if g.should_yield() { return; }
            }
            0x4B04 => {
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x4B08); g.pc = 0x4B6C; return;
            }
            0x4B08 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4B04;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B0C;
                if g.should_yield() { return; }
                continue;
            }
            0x4B0C => {
                g.tick(16); g.push16(0x4B0F); g.pc = 0x1E64; return;
            }
            0x4B0F => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4B02;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B12;
                if g.should_yield() { return; }
                continue;
            }
            0x4B12 => {
                g.tick(16); g.push16(0x4B15); g.pc = 0x4AD3; return;
            }
            0x4B15 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD09A, g.a);
                g.tick(12); g.write8(0xD099, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4B1D => {
                g.tick(8); g.a = 0x07;
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(8); g.c = 0x11;
                g.tick(12); g.set_de(0x0014);
                g.tick(16); g.push16(0x4B2D); g.pc = 0x4B53; return;
            }
            0x4B2D => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(12);
                g.pc = 0x4B36;
                if g.should_yield() { return; }
                continue;
            }
            0x4B30 => {
                g.tick(12); g.set_de(0x0014);
                g.tick(16); g.push16(0x4B36); g.pc = 0x4B53; return;
            }
            0x4B36 => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(12); g.set_de(0x0001);
                g.tick(16); g.push16(0x4B3D); g.pc = 0x4B53; return;
            }
            0x4B3D => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(12); g.set_de(0xFFEC);
                g.tick(16); g.push16(0x4B45); g.pc = 0x4B53; return;
            }
            0x4B45 => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(12); g.set_de(0xFFFF);
                g.tick(16); g.push16(0x4B4C); g.pc = 0x4B53; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1c_4b4c(g: &mut Gb) {
    loop {
        match g.pc {
            0x4B4C => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4B30;
                    return;
                }
                g.tick(8);
                g.pc = 0x4B52;
                if g.should_yield() { return; }
                continue;
            }
            0x4B52 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4B53 => {
                g.tick(8); g.push16(g.bc());
                g.pc = 0x4B54;
                if g.should_yield() { return; }
            }
            0x4B54 => {
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4B63;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B5E;
                if g.should_yield() { return; }
                continue;
            }
            0x4B5E => {
                g.tick(16); g.push16(0x4B61); g.pc = 0x4D8F; return;
            }
            0x4B61 => {
                g.tick(8); g.a = 0x07;
                g.pc = 0x4B63;
                if g.should_yield() { return; }
            }
            0x4B63 => {
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4B54;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B6A;
                if g.should_yield() { return; }
                continue;
            }
            0x4B6A => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4B6C => {
                g.tick(12); g.set_bc(0xFFEC);
                g.tick(12); g.set_de(0x0014);
                g.tick(12); g.a = g.read8(0xD09A);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD099);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(12); g.a = g.read8(0xD09E);
                g.tick(8); g.alu_cp(0x00);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4B98;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B81;
                if g.should_yield() { return; }
                continue;
            }
            0x4B81 => {
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4BA2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B85;
                if g.should_yield() { return; }
                continue;
            }
            0x4B85 => {
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4BAC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B89;
                if g.should_yield() { return; }
                continue;
            }
            0x4B89 => {
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4BB6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B8D;
                if g.should_yield() { return; }
                continue;
            }
            0x4B8D => {
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.pc = 0x4B8F;
                if g.should_yield() { return; }
            }
            0x4B8F => {
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xD09A, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xD099, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4B98 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4BC0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B9E;
                if g.should_yield() { return; }
                continue;
            }
            0x4B9E => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12);
                g.pc = 0x4B8D;
                if g.should_yield() { return; }
                continue;
            }
            0x4BA2 => {
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4BC0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4BA8;
                if g.should_yield() { return; }
                continue;
            }
            0x4BA8 => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(12);
                g.pc = 0x4B8D;
                if g.should_yield() { return; }
                continue;
            }
            0x4BAC => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4BC0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4BB2;
                if g.should_yield() { return; }
                continue;
            }
            0x4BB2 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12);
                g.pc = 0x4B8D;
                if g.should_yield() { return; }
                continue;
            }
            0x4BB6 => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4BC0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4BBC;
                if g.should_yield() { return; }
                continue;
            }
            0x4BBC => {
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x4B8D;
                if g.should_yield() { return; }
                continue;
            }
            0x4BC0 => {
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(12); g.a = g.read8(0xD09E);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4BCB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4BCA;
                if g.should_yield() { return; }
                continue;
            }
            0x4BCA => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x4BCB;
                if g.should_yield() { return; }
            }
            0x4BCB => {
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12);
                g.pc = 0x4B8F;
                if g.should_yield() { return; }
                continue;
            }
            0x4BD0 => {
                g.tick(12); g.set_hl(0x4BE8);
                g.pc = 0x4BD3;
                if g.should_yield() { return; }
            }
            0x4BD3 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4BE4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4BD8;
                if g.should_yield() { return; }
                continue;
            }
            0x4BD8 => {
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(16); g.push16(0x4BDD); g.pc = 0x3021; return;
            }
            0x4BDD => {
                g.tick(8); g.c = 0x02;
                g.tick(16); g.push16(0x4BE2); g.pc = 0x372F; return;
            }
            0x4BE2 => {
                g.tick(12);
                g.pc = 0x4BD3;
                if g.should_yield() { return; }
                continue;
            }
            0x4BE4 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4BD0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4BE7;
                if g.should_yield() { return; }
                continue;
            }
            0x4BE7 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4BF5 => {
                g.tick(8); g.c = 0x09;
                g.pc = 0x4BF7;
                if g.should_yield() { return; }
            }
            0x4BF7 => {
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.set_hl(0xC42C);
                g.tick(12); g.set_de(0xC440);
                g.tick(12); g.set_bc(0xFFD8);
                g.tick(16); g.push16(0x4C07); g.pc = 0x4C88; return;
            }
            0x4C07 => {
                g.tick(12); g.set_hl(0xC468);
                g.tick(12); g.set_de(0xC454);
                g.tick(12); g.set_bc(0x0028);
                g.tick(16); g.push16(0x4C13); g.pc = 0x4C88; return;
            }
            0x4C13 => {
                g.tick(12); g.set_hl(0xC3A8);
                g.tick(12); g.set_de(0xC3A9);
                g.tick(12); g.set_bc(0xFFFE);
                g.tick(16); g.push16(0x4C1F); g.pc = 0x4CB5; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1c_4c1f(g: &mut Gb) {
    loop {
        match g.pc {
            0x4C1F => {
                g.tick(12); g.set_hl(0xC3AB);
                g.tick(12); g.set_de(0xC3AA);
                g.tick(12); g.set_bc(0x0002);
                g.tick(16); g.push16(0x4C2B); g.pc = 0x4CB5; return;
            }
            0x4C2B => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.c = 0x06;
                g.tick(16); g.push16(0x4C34); g.pc = 0x372F; return;
            }
            0x4C34 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4BF7;
                    return;
                }
                g.tick(8);
                g.pc = 0x4C38;
                if g.should_yield() { return; }
                continue;
            }
            0x4C38 => {
                g.tick(16); g.push16(0x4C3B); g.pc = 0x4AD3; return;
            }
            0x4C3B => {
                g.tick(8); g.c = 0x0A;
                g.tick(16);
                g.pc = 0x372F;
                return;
            }
            0x4C40 => {
                g.tick(8); g.c = 0x09;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.pc = 0x4C45;
                if g.should_yield() { return; }
            }
            0x4C45 => {
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0xC4E0);
                g.tick(12); g.set_de(0xC4F4);
                g.tick(12); g.set_bc(0xFFD8);
                g.tick(16); g.push16(0x4C52); g.pc = 0x4C88; return;
            }
            0x4C52 => {
                g.tick(12); g.set_hl(0xC3B4);
                g.tick(12); g.set_de(0xC3A0);
                g.tick(12); g.set_bc(0x0028);
                g.tick(16); g.push16(0x4C5E); g.pc = 0x4C88; return;
            }
            0x4C5E => {
                g.tick(12); g.set_hl(0xC3B2);
                g.tick(12); g.set_de(0xC3B3);
                g.tick(12); g.set_bc(0xFFFE);
                g.tick(16); g.push16(0x4C6A); g.pc = 0x4CB5; return;
            }
            0x4C6A => {
                g.tick(12); g.set_hl(0xC3A1);
                g.tick(12); g.set_de(0xC3A0);
                g.tick(12); g.set_bc(0x0002);
                g.tick(16); g.push16(0x4C76); g.pc = 0x4CB5; return;
            }
            0x4C76 => {
                g.tick(16); g.push16(0x4C79); g.pc = 0x4D8F; return;
            }
            0x4C79 => {
                g.tick(16); g.push16(0x4C7C); g.pc = 0x3DDB; return;
            }
            0x4C7C => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4C45;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C80;
                if g.should_yield() { return; }
                continue;
            }
            0x4C80 => {
                g.tick(16); g.push16(0x4C83); g.pc = 0x4AD3; return;
            }
            0x4C83 => {
                g.tick(8); g.c = 0x0A;
                g.tick(16);
                g.pc = 0x372F;
                return;
            }
            0x4C88 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xCD3E, g.a);
                g.tick(8); g.c = 0x08;
                g.pc = 0x4C92;
                if g.should_yield() { return; }
            }
            0x4C92 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_bc(0x0014);
                g.tick(16); g.push16(0x4C9B); g.pc = 0x00B1; return;
            }
            0x4C9B => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xCD3E);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4C92;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CAA;
                if g.should_yield() { return; }
                continue;
            }
            0x4CAA => {
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(8); g.a = 0xFF;
                g.tick(8); g.c = 0x14;
                g.pc = 0x4CB0;
                if g.should_yield() { return; }
            }
            0x4CB0 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4CB0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CB4;
                if g.should_yield() { return; }
                continue;
            }
            0x4CB4 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4CB5 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xCD3E, g.a);
                g.tick(8); g.c = 0x09;
                g.pc = 0x4CBF;
                if g.should_yield() { return; }
            }
            0x4CBF => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.c = 0x12;
                g.pc = 0x4CC4;
                if g.should_yield() { return; }
            }
            0x4CC4 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.alu_add(0x14);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4CCC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CCB;
                if g.should_yield() { return; }
                continue;
            }
            0x4CCB => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x4CCC;
                if g.should_yield() { return; }
            }
            0x4CCC => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(8); g.alu_add(0x14);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4CD3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CD2;
                if g.should_yield() { return; }
                continue;
            }
            0x4CD2 => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.pc = 0x4CD3;
                if g.should_yield() { return; }
            }
            0x4CD3 => {
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4CC4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CD7;
                if g.should_yield() { return; }
                continue;
            }
            0x4CD7 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xCD3E);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4CBF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CE6;
                if g.should_yield() { return; }
                continue;
            }
            0x4CE6 => {
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(12); g.set_de(0x0014);
                g.tick(8); g.c = 0x12;
                g.pc = 0x4CED;
                if g.should_yield() { return; }
            }
            0x4CED => {
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4CED;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CF3;
                if g.should_yield() { return; }
                continue;
            }
            0x4CF3 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4CF4 => {
                g.tick(8); g.c = 0x12;
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_de(0xC4F5);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.pc = 0x4CFF;
                if g.should_yield() { return; }
            }
            0x4CFF => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x4D06); g.pc = 0x4D20; return;
            }
            0x4D06 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16); g.push16(0x4D0A); g.pc = 0x4D20; return;
            }
            0x4D0A => {
                g.tick(16); g.push16(0x4D0D); g.pc = 0x4D8F; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1c_4d0d(g: &mut Gb) {
    loop {
        match g.pc {
            0x4D0D => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0xFFEC);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0x0014);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4CFF;
                    return;
                }
                g.tick(8);
                g.pc = 0x4D1D;
                if g.should_yield() { return; }
                continue;
            }
            0x4D1D => {
                g.tick(16);
                g.pc = 0x4AD3;
                return;
            }
            0x4D20 => {
                g.tick(8); g.c = 0x0A;
                g.pc = 0x4D22;
                if g.should_yield() { return; }
            }
            0x4D22 => {
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4D22;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4D29;
                if g.should_yield() { return; }
                continue;
            }
            0x4D29 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4D2A => {
                g.tick(8); g.c = 0x14;
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_de(0xC3C7);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.pc = 0x4D35;
                if g.should_yield() { return; }
            }
            0x4D35 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x4D3C); g.pc = 0x4D4E; return;
            }
            0x4D3C => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16); g.push16(0x4D40); g.pc = 0x4D4E; return;
            }
            0x4D40 => {
                g.tick(16); g.push16(0x4D43); g.pc = 0x4D8F; return;
            }
            0x4D43 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4D35;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4D4B;
                if g.should_yield() { return; }
                continue;
            }
            0x4D4B => {
                g.tick(16);
                g.pc = 0x4AD3;
                return;
            }
            0x4D4E => {
                g.tick(8); g.c = 0x09;
                g.tick(12); g.set_de(0x0028);
                g.pc = 0x4D53;
                if g.should_yield() { return; }
            }
            0x4D53 => {
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4D53;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4D59;
                if g.should_yield() { return; }
                continue;
            }
            0x4D59 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4D5A => {
                g.tick(16); g.push16(0x4D5D); g.pc = 0x4D73; return;
            }
            0x4D5D => {
                g.tick(12); g.set_bc(0x000A);
                g.tick(12); g.set_hl(0x4DD7);
                g.tick(16); g.push16(0x4D66); g.pc = 0x4D7C; return;
            }
            0x4D66 => {
                g.tick(8); g.c = 0x0A;
                g.tick(8); g.b = 0x01;
                g.tick(12); g.set_hl(0x4E09);
                g.tick(16); g.push16(0x4D70); g.pc = 0x4D7C; return;
            }
            0x4D70 => {
                g.tick(16);
                g.pc = 0x4AD3;
                return;
            }
            0x4D73 => {
                g.tick(8); g.b = 0x03;
                g.tick(16); g.push16(0x4D78); g.pc = 0x4BD0; return;
            }
            0x4D78 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4D7C => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(16); g.push16(0x4D82); g.pc = 0x4DC6; return;
            }
            0x4D82 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0x0005);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(16); g.push16(0x4D8A); g.pc = 0x4D8F; return;
            }
            0x4D8A => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4D7C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4D8E;
                if g.should_yield() { return; }
                continue;
            }
            0x4D8E => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4D8F => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x4D96); g.pc = 0x3DDB; return;
            }
            0x4D96 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4D9A => {
                g.tick(16); g.push16(0x4D9D); g.pc = 0x4D73; return;
            }
            0x4D9D => {
                g.tick(8); g.c = 0x0A;
                g.tick(12); g.set_hl(0x4DD7);
                g.tick(12); g.set_de(0x4E09);
                g.pc = 0x4DA5;
                if g.should_yield() { return; }
            }
            0x4DA5 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x4DAD); g.pc = 0x4DC6; return;
            }
            0x4DAD => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x4DB3); g.pc = 0x4DC6; return;
            }
            0x4DB3 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0x0005);
                g.tick(8); g.alu_add_hl(g.bc());
                g.pc = 0x4DB8;
                if g.should_yield() { return; }
            }
            0x4DB8 => {
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(16); g.push16(0x4DBF); g.pc = 0x4D8F; return;
            }
            0x4DBF => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4DA5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4DC3;
                if g.should_yield() { return; }
                continue;
            }
            0x4DC3 => {
                g.tick(16);
                g.pc = 0x4AD3;
                return;
            }
            0x4DC6 => {
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCD3E, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(16);
                g.pc = 0x4E3B;
                if g.should_yield() { return; }
                continue;
            }
            0x4E3B => {
                g.tick(8); g.push16(g.hl());
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.pc = 0x4E3F;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1c_4e3f(g: &mut Gb) {
    loop {
        match g.pc {
            0x4E3F => {
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(12); g.a = g.read8(0xCD3E);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E4A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E47;
                if g.should_yield() { return; }
                continue;
            }
            0x4E47 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x4E4B;
                if g.should_yield() { return; }
                continue;
            }
            0x4E4A => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.pc = 0x4E4B;
                if g.should_yield() { return; }
            }
            0x4E4B => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E3F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E4E;
                if g.should_yield() { return; }
                continue;
            }
            0x4E4E => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_bc(0x0014);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E5B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E58;
                if g.should_yield() { return; }
                continue;
            }
            0x4E58 => {
                g.tick(12); g.set_bc(0xFFEC);
                g.pc = 0x4E5B;
                if g.should_yield() { return; }
            }
            0x4E5B => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4E61;
                if g.should_yield() { return; }
                continue;
            }
            0x4E61 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E3B;
                    return;
                }
                g.tick(8);
                g.pc = 0x4E64;
                if g.should_yield() { return; }
                continue;
            }
            0x4E64 => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x4E65;
                if g.should_yield() { return; }
            }
            0x4E65 => {
                g.tick(12); g.a = g.read8(0xCD3E);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E6E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E6B;
                if g.should_yield() { return; }
                continue;
            }
            0x4E6B => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(12);
                g.pc = 0x4E6F;
                if g.should_yield() { return; }
                continue;
            }
            0x4E6E => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x4E6F;
                if g.should_yield() { return; }
            }
            0x4E6F => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E65;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E72;
                if g.should_yield() { return; }
                continue;
            }
            0x4E72 => {
                g.tick(12);
                g.pc = 0x4E3B;
                return;
            }
            0x4EB4 => {
                g.tick(16); g.push16(0x4EB7); g.pc = 0x5126; return;
            }
            0x4EB7 => {
                g.tick(12); g.set_hl(0xCFCA);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFB7, g.a);
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.b = 0x00;
                g.tick(16); g.push16(0x4ECC); g.pc = 0x524E; return;
            }
            0x4ECC => {
                g.tick(12); g.set_hl(0xC3A1);
                g.tick(12); g.set_de(0xCD6D);
                g.tick(16); g.push16(0x4ED5); g.pc = 0x1723; return;
            }
            0x4ED5 => {
                g.tick(12); g.set_hl(0xC300);
                g.tick(12); g.set_de(0xC508);
                g.tick(12); g.set_bc(0x0010);
                g.tick(16); g.push16(0x4EE1); g.pc = 0x00B1; return;
            }
            0x4EE1 => {
                g.tick(12); g.set_hl(0x8040);
                g.tick(12); g.set_de(0x4FC4);
                g.tick(12); g.set_bc(0x1C04);
                g.tick(16); g.push16(0x4EED); g.pc = 0x1636; return;
            }
            0x4EED => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12);
                g.pc = 0x4F08;
                if g.should_yield() { return; }
                continue;
            }
            0x4EF4 => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_bc(0x0114);
                g.tick(16); g.push16(0x4EFD); g.pc = 0x1692; return;
            }
            0x4EFD => {
                g.tick(12); g.set_hl(0x4F95);
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.pc = 0x4F08;
                if g.should_yield() { return; }
            }
            0x4F08 => {
                g.tick(12); g.set_de(0xCEE9);
                g.tick(16); g.push16(0x4F0E); g.pc = 0x537A; return;
            }
            0x4F0E => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x4F13); g.pc = 0x52E1; return;
            }
            0x4F13 => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xCD5B, g.a);
                g.tick(12); g.set_hl(0xC310);
                g.tick(16); g.push16(0x4F1E); g.pc = 0x5302; return;
            }
            0x4F1E => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_de(0xCD6D);
                g.pc = 0x4F22;
                if g.should_yield() { return; }
            }
            0x4F21 => {
                g.tick(16); g.push16(0x4F24); g.pc = 0x122A; return;
            }
            0x4F22 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.pc = 0x4F24;
                if g.should_yield() { return; }
            }
            0x4F24 => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.alu_cp(0x50);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F22;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F29;
                if g.should_yield() { return; }
                continue;
            }
            0x4F29 => {
                g.tick(12); g.set_hl(0xC3A1);
                g.tick(12); g.set_de(0xCD6D);
                g.tick(16); g.push16(0x4F32); g.pc = 0x1723; return;
            }
            0x4F32 => {
                g.tick(12); g.set_hl(0xC310);
                g.tick(12); g.set_de(0xC518);
                g.tick(12); g.set_bc(0x0010);
                g.tick(16); g.push16(0x4F3E); g.pc = 0x00B1; return;
            }
            0x4F3E => {
                g.tick(16); g.push16(0x4F41); g.pc = 0x5753; return;
            }
            0x4F41 => {
                g.tick(16); g.push16(0x4F44); g.pc = 0x381E; return;
            }
            0x4F44 => {
                g.tick(8); g.a = g.read8(0xFFB5);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.alu_and(0xC3);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F3E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F4B;
                if g.should_yield() { return; }
                continue;
            }
            0x4F4B => {
                g.tick(8); g.a = 0x8C;
                g.tick(16); g.push16(0x4F50); g.pc = 0x2238; return;
            }
            0x4F50 => {
                g.tick(8);
                let v_t = g.b; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F68;
                    return;
                }
                g.tick(8);
                g.pc = 0x4F54;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1c_4f54(g: &mut Gb) {
    loop {
        match g.pc {
            0x4F54 => {
                g.tick(8);
                let v_t = g.b; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F77;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F58;
                if g.should_yield() { return; }
                continue;
            }
            0x4F58 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD09A, g.a);
                g.tick(8); g.write8(0xFFB7, g.a);
                g.tick(12); g.write8(0xD08A, g.a);
                g.tick(16); g.push16(0x4F64); g.pc = 0x5235; return;
            }
            0x4F64 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F68 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.alu_cp(0x2F);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F71;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F70;
                if g.should_yield() { return; }
                continue;
            }
            0x4F70 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x4F71;
                if g.should_yield() { return; }
            }
            0x4F71 => {
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(16);
                g.pc = 0x4EF4;
                return;
            }
            0x4F77 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F81;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F7F;
                if g.should_yield() { return; }
                continue;
            }
            0x4F7F => {
                g.tick(8); g.a = 0x2E;
                g.pc = 0x4F81;
                if g.should_yield() { return; }
            }
            0x4F81 => {
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(16);
                g.pc = 0x4EF4;
                return;
            }
            0x4FE4 => {
                g.tick(16); g.push16(0x4FE7); g.pc = 0x5126; return;
            }
            0x4FE7 => {
                g.tick(12); g.set_hl(0xCFCA);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x4FF2); g.pc = 0x5279; return;
            }
            0x4FF2 => {
                g.tick(16); g.push16(0x4FF5); g.pc = 0x2E93; return;
            }
            0x4FF5 => {
                g.tick(12); g.set_hl(0xC3A1);
                g.tick(16); g.push16(0x4FFB); g.pc = 0x1723; return;
            }
            0x4FFB => {
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(12); g.set_de(0x500D);
                g.tick(16); g.push16(0x5003); g.pc = 0x1723; return;
            }
            0x5003 => {
                g.tick(16); g.push16(0x5006); g.pc = 0x3852; return;
            }
            0x5006 => {
                g.tick(16); g.push16(0x5009); g.pc = 0x5235; return;
            }
            0x5009 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5014 => {
                g.tick(16); g.push16(0x5017); g.pc = 0x0082; return;
            }
            0x5017 => {
                g.tick(16); g.push16(0x501A); g.pc = 0x5126; return;
            }
            0x501A => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFB7, g.a);
                g.tick(16); g.push16(0x5021); g.pc = 0x07D7; return;
            }
            0x5021 => {
                g.tick(16); g.push16(0x5024); g.pc = 0x3683; return;
            }
            0x5024 => {
                g.tick(12); g.set_de(0x5171);
                g.tick(8); g.b = 0x05;
                g.tick(8); g.c = 0x0C;
                g.tick(12); g.set_hl(0x8040);
                g.tick(16); g.push16(0x5031); g.pc = 0x15FE; return;
            }
            0x5031 => {
                g.tick(12); g.set_de(0x511E);
                g.tick(12); g.set_hl(0x8ED0);
                g.tick(12); g.set_bc(0x1C01);
                g.tick(16); g.push16(0x503D); g.pc = 0x1636; return;
            }
            0x503D => {
                g.tick(16); g.push16(0x5040); g.pc = 0x50FB; return;
            }
            0x5040 => {
                g.tick(12); g.set_hl(0xCFCA);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_de(0x50F8);
                g.tick(16); g.push16(0x5051); g.pc = 0x1723; return;
            }
            0x5051 => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.b = 0x00;
                g.tick(16); g.push16(0x5059); g.pc = 0x524E; return;
            }
            0x5059 => {
                g.tick(12); g.set_hl(0xCD3E);
                g.tick(12); g.set_de(0xC3B2);
                g.pc = 0x505F;
                if g.should_yield() { return; }
            }
            0x505F => {
                g.tick(8); g.a = 0x7F;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xC3A3);
                g.tick(12); g.set_bc(0x010F);
                g.tick(16); g.push16(0x506D); g.pc = 0x1692; return;
            }
            0x506D => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.b = 0x04;
                g.tick(16); g.push16(0x5074); g.pc = 0x524E; return;
            }
            0x5074 => {
                g.tick(12); g.set_hl(0xC3A3);
                g.pc = 0x5077;
                if g.should_yield() { return; }
            }
            0x5077 => {
                g.tick(12); g.set_de(0xCD6D);
                g.tick(16); g.push16(0x507D); g.pc = 0x1723; return;
            }
            0x507D => {
                g.tick(8); g.c = 0x0F;
                g.tick(16); g.push16(0x5082); g.pc = 0x372F; return;
            }
            0x5082 => {
                g.tick(12); g.set_hl(0xC3B2);
                g.tick(8); g.write8(g.hl(), 0xED);
                g.tick(12); g.set_hl(0xC3B3);
                g.tick(8); g.write8(g.hl(), 0xEE);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x508D;
                if g.should_yield() { return; }
            }
            0x508D => {
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x5091); g.pc = 0x1E64; return;
            }
            0x5091 => {
                g.tick(16); g.push16(0x5094); g.pc = 0x381E; return;
            }
            0x5094 => {
                g.tick(8); g.a = g.read8(0xFFB5);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.alu_and(0xC3);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x508D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x509C;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_1c_509c(g: &mut Gb) {
    loop {
        match g.pc {
            0x509C => {
                g.tick(8);
                let v_t = g.b; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50AF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50A0;
                if g.should_yield() { return; }
                continue;
            }
            0x50A0 => {
                g.tick(8); g.a = 0x8C;
                g.tick(16); g.push16(0x50A5); g.pc = 0x2238; return;
            }
            0x50A5 => {
                g.tick(8);
                let v_t = g.b; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50CD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50A9;
                if g.should_yield() { return; }
                continue;
            }
            0x50A9 => {
                g.tick(8);
                let v_t = g.b; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50E3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50AD;
                if g.should_yield() { return; }
                continue;
            }
            0x50AD => {
                g.tick(12);
                g.pc = 0x50C0;
                if g.should_yield() { return; }
                continue;
            }
            0x50AF => {
                g.tick(8); g.a = 0x8E;
                g.tick(16); g.push16(0x50B4); g.pc = 0x2238; return;
            }
            0x50B4 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD719, g.a);
                g.tick(12); g.set_hl(0xD731);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x08; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.pc = 0x50C0;
                if g.should_yield() { return; }
            }
            0x50C0 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD09A, g.a);
                g.tick(8); g.write8(0xFFB7, g.a);
                g.tick(16); g.push16(0x50C9); g.pc = 0x3DD8; return;
            }
            0x50C9 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x50CD => {
                g.tick(12); g.set_de(0xC3B2);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50DD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50D6;
                if g.should_yield() { return; }
                continue;
            }
            0x50D6 => {
                g.tick(8); g.alu_cp(0xFE);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50CD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50DA;
                if g.should_yield() { return; }
                continue;
            }
            0x50DA => {
                g.tick(16);
                g.pc = 0x505F;
                return;
            }
            0x50DD => {
                g.tick(12); g.set_hl(0xCD3E);
                g.tick(16);
                g.pc = 0x505F;
                return;
            }
            0x50E3 => {
                g.tick(12); g.set_de(0xC3B3);
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50F3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50EC;
                if g.should_yield() { return; }
                continue;
            }
            0x50EC => {
                g.tick(8); g.alu_cp(0xFE);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x50E3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x50F0;
                if g.should_yield() { return; }
                continue;
            }
            0x50F0 => {
                g.tick(16);
                g.pc = 0x505F;
                return;
            }
            0x50F3 => {
                g.tick(12); g.set_hl(0xCD49);
                g.tick(12);
                g.pc = 0x50E3;
                if g.should_yield() { return; }
                continue;
            }
            0x50FB => {
                g.tick(12); g.set_hl(0xCD3D);
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD70A);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xD70B);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.set_bc(0x000B);
                g.pc = 0x510C;
                if g.should_yield() { return; }
            }
            0x510C => {
                g.tick(8);
                let v_r = g.cb_srl(g.d); g.d = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.e); g.e = v_r;
                g.tick(8); g.a = 0xFE;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5115;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5114;
                if g.should_yield() { return; }
                continue;
            }
            0x5114 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.pc = 0x5115;
                if g.should_yield() { return; }
            }
            0x5115 => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x510C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x511B;
                if g.should_yield() { return; }
                continue;
            }
            0x511B => {
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5126 => {
                g.tick(16); g.push16(0x5129); g.pc = 0x3DD8; return;
            }
            0x5129 => {
                g.tick(16); g.push16(0x512C); g.pc = 0x16DD; return;
            }
            0x512C => {
                g.tick(16); g.push16(0x512F); g.pc = 0x231C; return;
            }
            0x512F => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_bc(0x1212);
                g.tick(16); g.push16(0x5138); g.pc = 0x16F0; return;
            }
            0x5138 => {
                g.tick(16); g.push16(0x513B); g.pc = 0x0061; return;
            }
            0x513B => {
                g.tick(12); g.set_hl(0x5138);
                g.tick(12); g.set_de(0x9600);
                g.tick(12); g.set_bc(0x0100);
                g.tick(8); g.a = 0x04;
                g.tick(16); g.push16(0x5149); g.pc = 0x009D; return;
            }
            0x5149 => {
                g.tick(12); g.set_hl(0x574B);
                g.tick(12); g.set_de(0x8040);
                g.tick(12); g.set_bc(0x0008);
                g.tick(8); g.a = 0x1C;
                g.tick(16); g.push16(0x5157); g.pc = 0x15D4; return;
            }
            0x5157 => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_de(0x518A);
                g.pc = 0x515D;
                if g.should_yield() { return; }
            }
            0x515D => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5173;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5161;
                if g.should_yield() { return; }
                continue;
            }
            0x5161 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x0F);
                g.tick(8); g.alu_add(0x60);
                g.pc = 0x516C;
                if g.should_yield() { return; }
            }
            0x516C => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x516C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5170;
                if g.should_yield() { return; }
                continue;
            }
            0x5170 => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12);
                g.pc = 0x515D;
                if g.should_yield() { return; }
                continue;
            }
            0x5173 => {
                g.tick(16); g.push16(0x5176); g.pc = 0x007B; return;
            }
            0x5176 => {
                g.tick(8); g.b = 0x02;
                g.tick(16); g.push16(0x517B); g.pc = 0x3E05; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

