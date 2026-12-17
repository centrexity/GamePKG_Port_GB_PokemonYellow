// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x2F (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_2f_7450(g: &mut Gb) {
    loop {
        match g.pc {
            0x7450 => {
                g.tick(12); g.set_hl(0x74DE);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); g.ime = false; g.ime_delay = 0;
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF4F, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_de(0x0010);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(8); g.write8(0xFF51, g.a);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(8); g.write8(0xFF52, g.a);
                g.tick(12); g.set_de(0x9800);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.write8(0xFF53, g.a);
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.write8(0xFF54, g.a);
                g.tick(8); g.a = g.read8(0xFF40);
                g.tick(8); g.alu_and(0x80);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x748E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7482;
                if g.should_yield() { return; }
                continue;
            }
            0x7482 => {
                g.tick(8); g.a = g.read8(0xFF44);
                g.tick(8); g.alu_cp(0x90);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7482;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7488;
                if g.should_yield() { return; }
                continue;
            }
            0x7488 => {
                g.tick(8); g.a = g.read8(0xFF41);
                g.tick(8); g.alu_and(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7488;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x748E;
                if g.should_yield() { return; }
                continue;
            }
            0x748E => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.write8(0xFF55, g.a);
                g.tick(16); g.push16(0x7494); g.pc = 0x3082; return;
            }
            0x7494 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(8); g.write8(0xFF51, g.a);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(8); g.write8(0xFF52, g.a);
                g.tick(12); g.set_de(0x9C00);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.write8(0xFF53, g.a);
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.write8(0xFF54, g.a);
                g.tick(8); g.a = g.read8(0xFF40);
                g.tick(8); g.alu_and(0x80);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x74BD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x74B1;
                if g.should_yield() { return; }
                continue;
            }
            0x74B1 => {
                g.tick(8); g.a = g.read8(0xFF44);
                g.tick(8); g.alu_cp(0x90);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x74B1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x74B7;
                if g.should_yield() { return; }
                continue;
            }
            0x74B7 => {
                g.tick(8); g.a = g.read8(0xFF41);
                g.tick(8); g.alu_and(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x74B7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x74BD;
                if g.should_yield() { return; }
                continue;
            }
            0x74BD => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.write8(0xFF55, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x74CC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x74C7;
                if g.should_yield() { return; }
                continue;
            }
            0x74C7 => {
                g.tick(16); g.push16(0x74CA); g.pc = 0x74F8; return;
            }
            0x74CA => {
                g.tick(12);
                g.pc = 0x74D0;
                if g.should_yield() { return; }
                continue;
            }
            0x74CC => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(16); g.push16(0x74D0); g.pc = 0x755D; return;
                }
                g.tick(12);
                g.pc = 0x74D0;
                if g.should_yield() { return; }
                continue;
            }
            0x74D0 => {
                g.tick(16); g.push16(0x74D3); g.pc = 0x3082; return;
            }
            0x74D3 => {
                g.tick(8); g.a = g.read8(0xFF0F);
                g.tick(8);
                g.a = g.a & 0xFE;
                g.tick(8); g.write8(0xFF0F, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF4F, g.a);
                g.tick(4); if !g.ime { g.ime_delay = 1; }
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x74F8 => {
                g.tick(12); g.set_hl(0x9D83);
                g.tick(12); g.set_de(0xCC5D);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16); g.push16(0x7503); g.pc = 0x7551; return;
                }
                g.tick(12);
                g.pc = 0x7503;
                if g.should_yield() { return; }
                continue;
            }
            0x7503 => {
                g.tick(12); g.set_hl(0x9D87);
                g.tick(12); g.set_de(0xCC63);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16); g.push16(0x750E); g.pc = 0x7551; return;
                }
                g.tick(12);
                g.pc = 0x750E;
                if g.should_yield() { return; }
                continue;
            }
            0x750E => {
                g.tick(12); g.set_hl(0x9D8B);
                g.tick(12); g.set_de(0xCC69);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16); g.push16(0x7519); g.pc = 0x7551; return;
                }
                g.tick(12);
                g.pc = 0x7519;
                if g.should_yield() { return; }
                continue;
            }
            0x7519 => {
                g.tick(12); g.set_hl(0x9D8F);
                g.tick(12); g.set_de(0xCC6F);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16); g.push16(0x7524); g.pc = 0x7551; return;
                }
                g.tick(12);
                g.pc = 0x7524;
                if g.should_yield() { return; }
                continue;
            }
            0x7524 => {
                g.tick(12); g.set_hl(0x9DE3);
                g.tick(12); g.set_de(0xCC81);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16); g.push16(0x752F); g.pc = 0x7551; return;
                }
                g.tick(12);
                g.pc = 0x752F;
                if g.should_yield() { return; }
                continue;
            }
            0x752F => {
                g.tick(12); g.set_hl(0x9DE7);
                g.tick(12); g.set_de(0xCC87);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16); g.push16(0x753A); g.pc = 0x7551; return;
                }
                g.tick(12);
                g.pc = 0x753A;
                if g.should_yield() { return; }
                continue;
            }
            0x753A => {
                g.tick(12); g.set_hl(0x9DEB);
                g.tick(12); g.set_de(0xCC8D);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16); g.push16(0x7545); g.pc = 0x7551; return;
                }
                g.tick(12);
                g.pc = 0x7545;
                if g.should_yield() { return; }
                continue;
            }
            0x7545 => {
                g.tick(12); g.set_hl(0x9DEF);
                g.tick(12); g.set_de(0xCC93);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16); g.push16(0x7550); g.pc = 0x7551; return;
                }
                g.tick(12);
                g.pc = 0x7550;
                if g.should_yield() { return; }
                continue;
            }
            0x7550 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7551 => {
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_bc(0x001F);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x755D => {
                g.tick(12); g.set_hl(0x9C25);
                g.tick(12); g.set_de(0xCF36);
                g.tick(8); g.c = 0x06;
                g.pc = 0x7565;
                if g.should_yield() { return; }
            }
            0x7565 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_and(0x03);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0x0040);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0x0006);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7565;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7584;
                if g.should_yield() { return; }
                continue;
            }
            0x7584 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

