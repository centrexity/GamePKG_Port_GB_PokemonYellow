// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x03 (part 3).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_03_660c(g: &mut Gb) {
    loop {
        match g.pc {
            0x660C => {
                g.tick(12); g.set_bc(0x0011);
                g.pc = 0x660F;
                if g.should_yield() { return; }
            }
            0x660F => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0xC0);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x6620); g.pc = 0x6586; return;
            }
            0x6620 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x3F);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6627 => {
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(16); g.push16(0x662D); g.pc = 0x3A74; return;
            }
            0x662D => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6635 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(16); g.push16(0x663C); g.pc = 0x2F35; return;
            }
            0x663C => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x668F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x663F;
                if g.should_yield() { return; }
                continue;
            }
            0x663F => {
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x6643); g.pc = 0x66A8; return;
            }
            0x6643 => {
                g.tick(12); g.a = g.read8(0xD123);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x668F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x664A;
                if g.should_yield() { return; }
                continue;
            }
            0x664A => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x6654); g.pc = 0x2EC4; return;
            }
            0x6654 => {
                g.tick(16); g.push16(0x6657); g.pc = 0x3813; return;
            }
            0x6657 => {
                g.tick(12); g.set_hl(0x669E);
                g.tick(16); g.push16(0x665D); g.pc = 0x3C36; return;
            }
            0x665D => {
                g.tick(12); g.set_hl(0xC43A);
                g.tick(12); g.set_bc(0x080F);
                g.tick(8); g.a = 0x14;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x666B); g.pc = 0x3010; return;
            }
            0x666B => {
                g.tick(12); g.a = g.read8(0xD12D);
                g.tick(8); g.alu_cp(0x02);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6673;
                if g.should_yield() { return; }
                continue;
            }
            0x6673 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(16); g.push16(0x667A); g.pc = 0x2ABD; return;
            }
            0x667A => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(16); g.push16(0x6683); g.pc = 0x2EC4; return;
            }
            0x6683 => {
                g.tick(16); g.push16(0x6686); g.pc = 0x3813; return;
            }
            0x6686 => {
                g.tick(12); g.set_hl(0x6699);
                g.tick(16); g.push16(0x668C); g.pc = 0x3C36; return;
            }
            0x668C => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x668F => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0x66A3);
                g.tick(16); g.push16(0x6696); g.pc = 0x3C36; return;
            }
            0x6696 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x66A8 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD123, g.a);
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.alu_cp(0xC4);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x66D1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x66B4;
                if g.should_yield() { return; }
                continue;
            }
            0x66B4 => {
                g.tick(8); g.push16(g.af());
                g.tick(12); g.set_hl(0x66DD);
                g.tick(12); g.set_de(0xCEE9);
                g.tick(12); g.set_bc(0x000F);
                g.tick(16); g.push16(0x66C1); g.pc = 0x00B1; return;
            }
            0x66C1 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_hl(0xCEE9);
                g.tick(8); g.b = 0x02;
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x66CE); g.pc = 0x3EB4; return;
            }
            0x66CE => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x66D1;
                if g.should_yield() { return; }
                continue;
            }
            0x66D1 => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(16); g.push16(0x66D7); g.pc = 0x2F35; return;
            }
            0x66D7 => {
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x66D8;
                if g.should_yield() { return; }
                continue;
            }
            0x66D8 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD123, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x66E8 => {
                g.tick(12); g.set_de(0xDA7F);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x66F5;
                if g.should_yield() { return; }
            }
            0x66F5 => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x66F5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x66FF;
                if g.should_yield() { return; }
                continue;
            }
            0x66FF => {
                g.tick(16); g.push16(0x6702); g.pc = 0x132F; return;
            }
            0x6702 => {
                g.tick(12); g.set_hl(0xDD29);
                g.tick(12); g.set_bc(0x000B);
                g.tick(12); g.a = g.read8(0xDA7F);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6732;
                    return;
                }
                g.tick(8);
                g.pc = 0x670E;
                if g.should_yield() { return; }
                continue;
            }
            0x670E => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(16); g.push16(0x6712); g.pc = 0x3A74; return;
            }
            0x6712 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_bc(0x000B);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xDA7F);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x671F;
                if g.should_yield() { return; }
            }
            0x671F => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x6727); g.pc = 0x00B1; return;
            }
            0x6727 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(12); g.set_bc(0xFFF5);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x671F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6732;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_6732(g: &mut Gb) {
    loop {
        match g.pc {
            0x6732 => {
                g.tick(12); g.set_hl(0xD157);
                g.tick(12); g.set_de(0xDD29);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x673E); g.pc = 0x00B1; return;
            }
            0x673E => {
                g.tick(12); g.a = g.read8(0xDA7F);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x676E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6744;
                if g.should_yield() { return; }
                continue;
            }
            0x6744 => {
                g.tick(12); g.set_hl(0xDE05);
                g.tick(12); g.set_bc(0x000B);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(16); g.push16(0x674E); g.pc = 0x3A74; return;
            }
            0x674E => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_bc(0x000B);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xDA7F);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x675B;
                if g.should_yield() { return; }
            }
            0x675B => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x6763); g.pc = 0x00B1; return;
            }
            0x6763 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(12); g.set_bc(0xFFF5);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x675B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x676E;
                if g.should_yield() { return; }
                continue;
            }
            0x676E => {
                g.tick(12); g.set_hl(0xDE05);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD07C, g.a);
                g.tick(8); g.a = 0x4E;
                g.tick(16); g.push16(0x677B); g.pc = 0x3EB4; return;
            }
            0x677B => {
                g.tick(12); g.a = g.read8(0xDA7F);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x67AB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6781;
                if g.should_yield() { return; }
                continue;
            }
            0x6781 => {
                g.tick(12); g.set_hl(0xDA95);
                g.tick(12); g.set_bc(0x0021);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(16); g.push16(0x678B); g.pc = 0x3A74; return;
            }
            0x678B => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_bc(0x0021);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xDA7F);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x6798;
                if g.should_yield() { return; }
            }
            0x6798 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_bc(0x0021);
                g.tick(16); g.push16(0x67A0); g.pc = 0x00B1; return;
            }
            0x67A0 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(12); g.set_bc(0xFFDF);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6798;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x67AB;
                if g.should_yield() { return; }
                continue;
            }
            0x67AB => {
                g.tick(12); g.a = g.read8(0xCFF2);
                g.tick(12); g.write8(0xCFE7, g.a);
                g.tick(12); g.set_hl(0xCFE4);
                g.tick(12); g.set_de(0xDA95);
                g.tick(12); g.set_bc(0x000C);
                g.tick(16); g.push16(0x67BD); g.pc = 0x00B1; return;
            }
            0x67BD => {
                g.tick(12); g.set_hl(0xD358);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.push16(g.de());
                g.tick(12); g.a = g.read8(0xD126);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.set_hl(0x4DC0);
                g.tick(8); g.b = 0x16;
                g.tick(16); g.push16(0x67D3); g.pc = 0x3E84; return;
            }
            0x67D3 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.a = g.read8(0xFF96);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.b = 0x0A;
                g.pc = 0x67E3;
                if g.should_yield() { return; }
            }
            0x67E3 => {
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x67E3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x67E8;
                if g.should_yield() { return; }
                continue;
            }
            0x67E8 => {
                g.tick(12); g.set_hl(0xCFF0);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.set_hl(0xCFFD);
                g.tick(8); g.b = 0x04;
                g.pc = 0x67F5;
                if g.should_yield() { return; }
            }
            0x67F5 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x67F5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x67FB;
                if g.should_yield() { return; }
                continue;
            }
            0x67FB => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.alu_cp(0x26);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6807;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6802;
                if g.should_yield() { return; }
                continue;
            }
            0x6802 => {
                g.tick(8); g.a = 0x60;
                g.tick(12); g.write8(0xDA9C, g.a);
                g.pc = 0x6807;
                if g.should_yield() { return; }
            }
            0x6807 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6808 => {
                g.tick(12); g.a = g.read8(0xD366);
                g.tick(12); g.set_hl(0x6834);
                g.tick(12); g.set_de(0x0001);
                g.tick(16); g.push16(0x6814); g.pc = 0x3DA7; return;
            }
            0x6814 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6815;
                if g.should_yield() { return; }
                continue;
            }
            0x6815 => {
                g.tick(12); g.set_hl(0x6840);
                g.tick(12); g.a = g.read8(0xD366);
                g.tick(8); g.alu_cp(0x0E);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x682A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x681F;
                if g.should_yield() { return; }
                continue;
            }
            0x681F => {
                g.tick(8); g.alu_cp(0x07);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x682A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6823;
                if g.should_yield() { return; }
                continue;
            }
            0x6823 => {
                g.tick(8); g.alu_cp(0x05);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x682A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6827;
                if g.should_yield() { return; }
                continue;
            }
            0x6827 => {
                g.tick(12); g.set_hl(0x683E);
                g.pc = 0x682A;
                if g.should_yield() { return; }
            }
            0x682A => {
                g.tick(12); g.a = g.read8(0xCFC5);
                g.tick(12); g.set_de(0x0001);
                g.tick(16); g.push16(0x6833); g.pc = 0x3DA7; return;
            }
            0x6833 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6842 => {
                g.tick(16); g.push16(0x6845); g.pc = 0x0B06; return;
            }
            0x6845 => {
                g.tick(16);
                g.pc = 0x231C;
                return;
            }
            0x6848 => {
                g.tick(12); g.set_hl(0x4B95);
                g.tick(12); g.set_de(0xCEE9);
                g.tick(8); g.c = 0x00;
                g.pc = 0x6850;
                if g.should_yield() { return; }
            }
            0x6850 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6869;
                    return;
                }
                g.tick(8);
                g.pc = 0x6855;
                if g.should_yield() { return; }
                continue;
            }
            0x6855 => {
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16); g.push16(0x685E); g.pc = 0x686D; return;
                }
                g.tick(12);
                g.pc = 0x685E;
                if g.should_yield() { return; }
                continue;
            }
            0x685E => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16); g.push16(0x6863); g.pc = 0x686D; return;
                }
                g.tick(12);
                g.pc = 0x6863;
                if g.should_yield() { return; }
                continue;
            }
            0x6863 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(12);
                g.pc = 0x6850;
                if g.should_yield() { return; }
                continue;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_6869(g: &mut Gb) {
    loop {
        match g.pc {
            0x6869 => {
                g.tick(8); g.a = 0xFF;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x686D => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.b = 0x0A;
                g.pc = 0x6870;
                if g.should_yield() { return; }
            }
            0x6870 => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6879;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6876;
                if g.should_yield() { return; }
                continue;
            }
            0x6876 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.pc = 0x6879;
                if g.should_yield() { return; }
            }
            0x6879 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6870;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x687E;
                if g.should_yield() { return; }
                continue;
            }
            0x687E => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6880 => {
                g.tick(12); g.set_de(0xCD3F);
                g.tick(12); g.set_hl(0x6913);
                g.tick(12); g.set_bc(0x0008);
                g.tick(16); g.push16(0x688C); g.pc = 0x00B1; return;
            }
            0x688C => {
                g.tick(12); g.set_hl(0xCD49);
                g.tick(12); g.set_bc(0x0008);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x6896); g.pc = 0x166E; return;
            }
            0x6896 => {
                g.tick(12); g.set_de(0xCD49);
                g.tick(12); g.set_hl(0xCD3F);
                g.tick(12); g.a = g.read8(0xD355);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.c = 0x08;
                g.pc = 0x68A2;
                if g.should_yield() { return; }
            }
            0x68A2 => {
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x68AD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x68A6;
                if g.should_yield() { return; }
                continue;
            }
            0x68A6 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x01;
                g.tick(4); g.write8(g.de(), g.a);
                g.pc = 0x68AD;
                if g.should_yield() { return; }
            }
            0x68AD => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x68A2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x68B2;
                if g.should_yield() { return; }
                continue;
            }
            0x68B2 => {
                g.tick(12); g.set_hl(0xCD3D);
                g.tick(8); g.a = 0xD8;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x60);
                g.tick(12); g.set_hl(0xC47E);
                g.tick(12); g.set_de(0xCD49);
                g.tick(16); g.push16(0x68C3); g.pc = 0x68C9; return;
            }
            0x68C3 => {
                g.tick(12); g.set_hl(0xC4BA);
                g.tick(12); g.set_de(0xCD4D);
                g.pc = 0x68C9;
                if g.should_yield() { return; }
            }
            0x68C9 => {
                g.tick(8); g.c = 0x04;
                g.pc = 0x68CB;
                if g.should_yield() { return; }
            }
            0x68CB => {
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCD3D, g.a);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.a = g.read8(0xCD3E);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x68E1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x68DC;
                if g.should_yield() { return; }
                continue;
            }
            0x68DC => {
                g.tick(16); g.push16(0x68DF); g.pc = 0x690E; return;
            }
            0x68DF => {
                g.tick(12);
                g.pc = 0x68E4;
                if g.should_yield() { return; }
                continue;
            }
            0x68E1 => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x68E4;
                if g.should_yield() { return; }
            }
            0x68E4 => {
                g.tick(12); g.write8(0xCD3E, g.a);
                g.tick(12); g.set_de(0x0013);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12); g.a = g.read8(0xCD3F);
                g.tick(16); g.push16(0x68F1); g.pc = 0x690E; return;
            }
            0x68F1 => {
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(16); g.push16(0x68F5); g.pc = 0x690E; return;
            }
            0x68F5 => {
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0xCD40);
                g.tick(12); g.set_de(0xCD3F);
                g.tick(12); g.set_bc(0x0008);
                g.tick(16); g.push16(0x6902); g.pc = 0x00B1; return;
            }
            0x6902 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_de(0x0004);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x68CB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x690D;
                if g.should_yield() { return; }
                continue;
            }
            0x690D => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x690E => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6D1B => {
                g.tick(16); g.push16(0x6D1E); g.pc = 0x3ED7; return;
            }
            0x6D1E => {
                g.tick(12); g.set_hl(0xC6E8);
                g.tick(12); g.a = g.read8(0xD368);
                g.tick(8); g.alu_add(0x06);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.e = 0x03;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6D38;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6D34;
                if g.should_yield() { return; }
                continue;
            }
            0x6D34 => {
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6D34;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6D38;
                if g.should_yield() { return; }
                continue;
            }
            0x6D38 => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.a = g.read8(0xD09E);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD35E);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xD35F);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(16); g.push16(0x6D48); g.pc = 0x6DCB; return;
            }
            0x6D48 => {
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6D49;
                if g.should_yield() { return; }
                continue;
            }
            0x6D49 => {
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(8); g.h = 0x00;
                g.tick(8); g.e = 0x06;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(16); g.push16(0x6D58); g.pc = 0x6DCB; return;
            }
            0x6D58 => {
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6D59;
                if g.should_yield() { return; }
                continue;
            }
            0x6D59 => {
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6D5E;
                if g.should_yield() { return; }
                continue;
            }
            0x6D5E => {
                g.tick(8); g.a = g.read8(0xFFBA);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = g.read8(0xFFD7);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.write8(0xFFD7, g.a);
                g.tick(16); g.push16(0x6D6C); g.pc = 0x0B06; return;
            }
            0x6D6C => {
                g.tick(16); g.push16(0x6D6F); g.pc = 0x3E03; return;
            }
            0x6D6F => {
                g.tick(12); g.set_hl(0xD525);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.set_de(0xFFC0);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(8); g.alu_and(0x03);
                g.tick(8); g.alu_or(0x98);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xCEE9, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xCEEA, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFFBE, g.a);
                g.tick(8); g.c = 0x09;
                g.pc = 0x6D8C;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_6d8c(g: &mut Gb) {
    loop {
        match g.pc {
            0x6D8C => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xC378);
                g.tick(12); g.set_de(0x0014);
                g.tick(8); g.a = g.read8(0xFFBE);
                g.pc = 0x6D97;
                if g.should_yield() { return; }
            }
            0x6D97 => {
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6D97;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6D9B;
                if g.should_yield() { return; }
                continue;
            }
            0x6D9B => {
                g.tick(16); g.push16(0x6D9E); g.pc = 0x0BAA; return;
            }
            0x6D9E => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_de(0x0020);
                g.tick(8); g.a = g.read8(0xFFBE);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x6DA5;
                if g.should_yield() { return; }
            }
            0x6DA5 => {
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(8); g.alu_and(0x03);
                g.tick(8); g.alu_or(0x98);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6DA5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6DAE;
                if g.should_yield() { return; }
                continue;
            }
            0x6DAE => {
                g.tick(8); g.write8(0xFFD2, g.a);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(8); g.write8(0xFFD1, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFFD0, g.a);
                g.tick(16); g.push16(0x6DBA); g.pc = 0x1E64; return;
            }
            0x6DBA => {
                g.tick(12); g.set_hl(0xFFBE);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6D8C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6DC4;
                if g.should_yield() { return; }
                continue;
            }
            0x6DC4 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFFD7, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6DCB => {
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6DCE;
                if g.should_yield() { return; }
                continue;
            }
            0x6DCE => {
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6DD1 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD6A, g.a);
                g.tick(12); g.a = g.read8(0xD366);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6DE8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6DDB;
                if g.should_yield() { return; }
                continue;
            }
            0x6DDB => {
                g.tick(8); g.alu_cp(0x07);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6DF4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6DDF;
                if g.should_yield() { return; }
                continue;
            }
            0x6DDF => {
                g.tick(12); g.a = g.read8(0xCFC5);
                g.tick(8); g.alu_cp(0x50);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6DF4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6DE6;
                if g.should_yield() { return; }
                continue;
            }
            0x6DE6 => {
                g.tick(12);
                g.pc = 0x6DFF;
                if g.should_yield() { return; }
                continue;
            }
            0x6DE8 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.a = g.read8(0xCFC5);
                g.tick(8); g.alu_cp(0x3D);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6DFF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6DF0;
                if g.should_yield() { return; }
                continue;
            }
            0x6DF0 => {
                g.tick(8); g.alu_cp(0x52);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6DFF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6DF4;
                if g.should_yield() { return; }
                continue;
            }
            0x6DF4 => {
                g.tick(12); g.set_hl(0x6DFA);
                g.tick(16);
                g.pc = 0x3C36;
                return;
            }
            0x6DFF => {
                g.tick(12); g.write8(0xCD4D, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCD6A, g.a);
                g.tick(12); g.a = g.read8(0xCF91);
                g.tick(12); g.set_hl(0xD2B4);
                g.tick(16); g.push16(0x6E10); g.pc = 0x139A; return;
            }
            0x6E10 => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x6E18); g.pc = 0x3DD8; return;
            }
            0x6E18 => {
                g.tick(16); g.push16(0x6E1B); g.pc = 0x0082; return;
            }
            0x6E1B => {
                g.tick(16); g.push16(0x6E1E); g.pc = 0x3DC2; return;
            }
            0x6E1E => {
                g.tick(8); g.a = 0x90;
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(16); g.push16(0x6E25); g.pc = 0x3DDB; return;
            }
            0x6E25 => {
                g.tick(16); g.push16(0x6E28); g.pc = 0x1E6F; return;
            }
            0x6E28 => {
                g.tick(16); g.push16(0x6E2B); g.pc = 0x0B06; return;
            }
            0x6E2B => {
                g.tick(16); g.push16(0x6E2E); g.pc = 0x36EC; return;
            }
            0x6E2E => {
                g.tick(16); g.push16(0x6E31); g.pc = 0x3DDB; return;
            }
            0x6E31 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(12); g.set_hl(0x6E6F);
                g.tick(16); g.push16(0x6E3A); g.pc = 0x3C36; return;
            }
            0x6E3A => {
                g.tick(16); g.push16(0x6E3D); g.pc = 0x36F8; return;
            }
            0x6E3D => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(16); g.push16(0x6E4A); g.pc = 0x6E74; return;
            }
            0x6E4A => {
                g.tick(12); g.set_de(0x6F80);
                g.tick(16); g.push16(0x6E50); g.pc = 0x6F1F; return;
            }
            0x6E50 => {
                g.tick(16); g.push16(0x6E53); g.pc = 0x6D59; return;
            }
            0x6E53 => {
                g.tick(8); g.b = 0x1E;
                g.tick(12); g.set_hl(0x6037);
                g.tick(16); g.push16(0x6E5B); g.pc = 0x3E84; return;
            }
            0x6E5B => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(8); g.a = 0xAC;
                g.tick(16); g.push16(0x6E65); g.pc = 0x2238; return;
            }
            0x6E65 => {
                g.tick(8); g.a = 0x90;
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(16); g.push16(0x6E6C); g.pc = 0x231C; return;
            }
            0x6E6C => {
                g.tick(16);
                g.pc = 0x6D59;
                return;
            }
            0x6E74 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD50, g.a);
                g.tick(8); g.a = 0xE4;
                g.tick(8); g.write8(0xFF49, g.a);
                g.tick(16); g.push16(0x6E7F); g.pc = 0x3061; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_6e7f(g: &mut Gb) {
    loop {
        match g.pc {
            0x6E7F => {
                g.tick(12); g.a = g.read8(0xCD4D);
                g.tick(8); g.alu_cp(0x52);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6EA0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6E86;
                if g.should_yield() { return; }
                continue;
            }
            0x6E86 => {
                g.tick(12); g.set_de(0x42D0);
                g.tick(12); g.set_hl(0x8FC0);
                g.tick(12); g.set_bc(0x1902);
                g.tick(16); g.push16(0x6E92); g.pc = 0x15FE; return;
            }
            0x6E92 => {
                g.tick(12); g.set_de(0x43D0);
                g.tick(12); g.set_hl(0x8FE0);
                g.tick(12); g.set_bc(0x1902);
                g.tick(16); g.push16(0x6E9E); g.pc = 0x15FE; return;
            }
            0x6E9E => {
                g.tick(12);
                g.pc = 0x6ED5;
                if g.should_yield() { return; }
                continue;
            }
            0x6EA0 => {
                g.tick(12); g.set_hl(0x8FC0);
                g.tick(16); g.push16(0x6EA6); g.pc = 0x6ECC; return;
            }
            0x6EA6 => {
                g.tick(12); g.set_hl(0x8FD0);
                g.tick(16); g.push16(0x6EAC); g.pc = 0x6ECC; return;
            }
            0x6EAC => {
                g.tick(12); g.set_hl(0x8FE0);
                g.tick(16); g.push16(0x6EB2); g.pc = 0x6ECC; return;
            }
            0x6EB2 => {
                g.tick(12); g.set_hl(0x8FF0);
                g.tick(16); g.push16(0x6EB8); g.pc = 0x6ECC; return;
            }
            0x6EB8 => {
                g.tick(16); g.push16(0x6EBB); g.pc = 0x6ED5; return;
            }
            0x6EBB => {
                g.tick(12); g.set_hl(0xC393);
                g.tick(12); g.set_de(0x0004);
                g.tick(8); g.a = 0x30;
                g.tick(4); let v_t = g.e; g.c = v_t;
                g.pc = 0x6EC4;
                if g.should_yield() { return; }
            }
            0x6EC4 => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_xor(0x60);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6EC4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6ECB;
                if g.should_yield() { return; }
                continue;
            }
            0x6ECB => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6ECC => {
                g.tick(12); g.set_de(0x4787);
                g.tick(12); g.set_bc(0x1E01);
                g.tick(16);
                g.pc = 0x15FE;
                return;
            }
            0x6ED5 => {
                g.tick(16); g.push16(0x6ED8); g.pc = 0x6EE8; return;
            }
            0x6ED8 => {
                g.tick(8); g.a = 0x09;
                g.tick(12); g.set_de(0x6EE0);
                g.tick(16);
                g.pc = 0x3A84;
                return;
            }
            0x6EE8 => {
                g.tick(12); g.set_hl(0xC104);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.a = g.read8(0xCD50);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.set_hl(0x6F0F);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6F04;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6F01;
                if g.should_yield() { return; }
                continue;
            }
            0x6F01 => {
                g.tick(12); g.set_hl(0x6F17);
                g.pc = 0x6F04;
                if g.should_yield() { return; }
            }
            0x6F04 => {
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6F1F => {
                g.tick(8); g.push16(g.de());
                g.tick(12); g.a = g.read8(0xD368);
                g.tick(8); g.alu_add(0x06);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0xD35E);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6F47;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6F37;
                if g.should_yield() { return; }
                continue;
            }
            0x6F37 => {
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6F4F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6F3B;
                if g.should_yield() { return; }
                continue;
            }
            0x6F3B => {
                g.tick(8); g.alu_cp(0x08);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6F57;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6F3F;
                if g.should_yield() { return; }
                continue;
            }
            0x6F3F => {
                g.tick(12); g.a = g.read8(0xD363);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6F60;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6F45;
                if g.should_yield() { return; }
                continue;
            }
            0x6F45 => {
                g.tick(12);
                g.pc = 0x6F6C;
                if g.should_yield() { return; }
                continue;
            }
            0x6F47 => {
                g.tick(12); g.a = g.read8(0xD362);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6F60;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6F4D;
                if g.should_yield() { return; }
                continue;
            }
            0x6F4D => {
                g.tick(12);
                g.pc = 0x6F5F;
                if g.should_yield() { return; }
                continue;
            }
            0x6F4F => {
                g.tick(12); g.a = g.read8(0xD362);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6F61;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6F55;
                if g.should_yield() { return; }
                continue;
            }
            0x6F55 => {
                g.tick(12);
                g.pc = 0x6F60;
                if g.should_yield() { return; }
                continue;
            }
            0x6F57 => {
                g.tick(12); g.a = g.read8(0xD363);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6F66;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6F5D;
                if g.should_yield() { return; }
                continue;
            }
            0x6F5D => {
                g.tick(12);
                g.pc = 0x6F60;
                if g.should_yield() { return; }
                continue;
            }
            0x6F5F => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.pc = 0x6F60;
                if g.should_yield() { return; }
            }
            0x6F60 => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.pc = 0x6F61;
                if g.should_yield() { return; }
            }
            0x6F61 => {
                g.tick(8); g.e = 0x02;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12);
                g.pc = 0x6F70;
                if g.should_yield() { return; }
                continue;
            }
            0x6F66 => {
                g.tick(8); g.e = 0x01;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(12);
                g.pc = 0x6F70;
                if g.should_yield() { return; }
                continue;
            }
            0x6F6C => {
                g.tick(8); g.e = 0x03;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.de());
                g.pc = 0x6F70;
                if g.should_yield() { return; }
            }
            0x6F70 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x6F73;
                if g.should_yield() { return; }
            }
            0x6F73 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6F79;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_6f79(g: &mut Gb) {
    loop {
        match g.pc {
            0x6F79 => {
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6F73;
                    return;
                }
                g.tick(8);
                g.pc = 0x6F7C;
                if g.should_yield() { return; }
                continue;
            }
            0x6F7C => {
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6F80 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4);
                g.tick(8); g.sp = g.sp.wrapping_add(1);
                g.tick(4); let v_t = g.h; g.l = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.h; g.c = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.l = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.pc = 0x6F93;
                if g.should_yield() { return; }
            }
            0x6F93 => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0x0C);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x6FA5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6F9A;
                if g.should_yield() { return; }
                continue;
            }
            0x6F9A => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x01;
                g.tick(12); g.set_hl(0xD70A);
                g.tick(8); g.a = 0x10;
                g.tick(16); g.push16(0x6FA5); g.pc = 0x3EB4; return;
            }
            0x6FA5 => {
                g.tick(12); g.set_hl(0x469B);
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(8); g.alu_sub(0x92);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(8); g.alu_sbc(0x48);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(8); g.write8(0xFF95, g.a);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(8); g.write8(0xFF98, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(8); g.b = 0x02;
                g.tick(16); g.push16(0x6FD0); g.pc = 0x38B2; return;
            }
            0x6FD0 => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.set_de(0xD5CD);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x6FDB;
                if g.should_yield() { return; }
            }
            0x6FDB => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6FED;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6FE0;
                if g.should_yield() { return; }
                continue;
            }
            0x6FE0 => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x6FED;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6FE3;
                if g.should_yield() { return; }
                continue;
            }
            0x6FE3 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12);
                g.pc = 0x6FDB;
                if g.should_yield() { return; }
                continue;
            }
            0x6FED => {
                g.tick(8); g.a = 0xFF;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6FF1 => {
                g.tick(12); g.set_hl(0xD5A5);
                g.tick(12); g.set_bc(0x0020);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x6FFB); g.pc = 0x166E; return;
            }
            0x6FFB => {
                g.tick(12); g.set_hl(0x4892);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD047, g.a);
                g.pc = 0x7002;
                if g.should_yield() { return; }
            }
            0x7002 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7006;
                if g.should_yield() { return; }
                continue;
            }
            0x7006 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x11);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7019;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x700D;
                if g.should_yield() { return; }
                continue;
            }
            0x700D => {
                g.tick(12); g.set_hl(0xD5A5);
                g.tick(12); g.a = g.read8(0xD047);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x01;
                g.tick(16); g.push16(0x7019); g.pc = 0x7062; return;
            }
            0x7019 => {
                g.tick(12); g.set_hl(0xD047);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x7002;
                if g.should_yield() { return; }
                continue;
            }
            0x7022 => {
                g.tick(8); g.a = g.read8(0xFFDA);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.set_hl(0xD5CD);
                g.pc = 0x702A;
                if g.should_yield() { return; }
            }
            0x702A => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7040;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x702F;
                if g.should_yield() { return; }
                continue;
            }
            0x702F => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x702A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7033;
                if g.should_yield() { return; }
                continue;
            }
            0x7033 => {
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x02;
                g.tick(12); g.set_hl(0xD5A5);
                g.tick(16); g.push16(0x703C); g.pc = 0x7062; return;
            }
            0x703C => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7041;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7040;
                if g.should_yield() { return; }
                continue;
            }
            0x7040 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x7041;
                if g.should_yield() { return; }
            }
            0x7041 => {
                g.tick(8); g.write8(0xFFE5, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7044 => {
                g.tick(12); g.set_hl(0xD5A5);
                g.tick(12); g.a = g.read8(0xCC4D);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(16); g.push16(0x7050); g.pc = 0x7062; return;
            }
            0x7050 => {
                g.tick(16);
                g.pc = 0x231C;
                return;
            }
            0x7053 => {
                g.tick(12); g.set_hl(0xD5A5);
                g.tick(12); g.a = g.read8(0xCC4D);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x01;
                g.tick(16); g.push16(0x705F); g.pc = 0x7062; return;
            }
            0x705F => {
                g.tick(16);
                g.pc = 0x231C;
                return;
            }
            0x7062 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.alu_and(0x07);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x7076;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7075;
                if g.should_yield() { return; }
                continue;
            }
            0x7075 => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.pc = 0x7076;
                if g.should_yield() { return; }
            }
            0x7076 => {
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(8); g.d = 0x01;
                g.pc = 0x7079;
                if g.should_yield() { return; }
            }
            0x7079 => {
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7080;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x707C;
                if g.should_yield() { return; }
                continue;
            }
            0x707C => {
                g.tick(8);
                let v_r = g.cb_sla(g.d); g.d = v_r;
                g.tick(12);
                g.pc = 0x7079;
                if g.should_yield() { return; }
                continue;
            }
            0x7080 => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x708F;
                    return;
                }
                g.tick(8);
                g.pc = 0x7084;
                if g.should_yield() { return; }
                continue;
            }
            0x7084 => {
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7098;
                    return;
                }
                g.tick(8);
                g.pc = 0x7088;
                if g.should_yield() { return; }
                continue;
            }
            0x7088 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x709C;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_708f(g: &mut Gb) {
    loop {
        match g.pc {
            0x708F => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.alu_xor(0xFF);
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12);
                g.pc = 0x709C;
                if g.should_yield() { return; }
                continue;
            }
            0x7098 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                g.pc = 0x709C;
                if g.should_yield() { return; }
            }
            0x709C => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x70A1 => {
                g.tick(12); g.a = g.read8(0xD727);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x70A7;
                if g.should_yield() { return; }
                continue;
            }
            0x70A7 => {
                g.tick(12); g.a = g.read8(0xCD60);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x70AD;
                if g.should_yield() { return; }
                continue;
            }
            0x70AD => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x70B3); g.pc = 0x0983; return;
            }
            0x70B3 => {
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(12); g.write8(0xD717, g.a);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x7159;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x70BC;
                if g.should_yield() { return; }
                continue;
            }
            0x70BC => {
                g.tick(12); g.set_hl(0xC101);
                g.tick(8); g.d = 0x00;
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x70CC); g.pc = 0x3555; return;
            }
            0x70CC => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x10);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x7159;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x70D2;
                if g.should_yield() { return; }
                continue;
            }
            0x70D2 => {
                g.tick(12); g.set_hl(0xCD60);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(6, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x70DA;
                if g.should_yield() { return; }
                continue;
            }
            0x70DA => {
                g.tick(8); g.a = g.read8(0xFFB4);
                g.tick(8); g.alu_and(0xF0);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x70DF;
                if g.should_yield() { return; }
                continue;
            }
            0x70DF => {
                g.tick(8); g.a = 0x5A;
                g.tick(16); g.push16(0x70E4); g.pc = 0x3EB4; return;
            }
            0x70E4 => {
                g.tick(12); g.a = g.read8(0xD71B);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x7159;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x70EB;
                if g.should_yield() { return; }
                continue;
            }
            0x70EB => {
                g.tick(8); g.a = g.read8(0xFFB4);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7105;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x70F5;
                if g.should_yield() { return; }
                continue;
            }
            0x70F5 => {
                g.tick(8); g.alu_cp(0x08);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x710D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x70F9;
                if g.should_yield() { return; }
                continue;
            }
            0x70F9 => {
                g.tick(8); g.alu_cp(0x0C);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7115;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x70FD;
                if g.should_yield() { return; }
                continue;
            }
            0x70FD => {
                g.tick(8);
                let v_t = g.b; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7100;
                if g.should_yield() { return; }
                continue;
            }
            0x7100 => {
                g.tick(12); g.set_de(0x712B);
                g.tick(12);
                g.pc = 0x711B;
                if g.should_yield() { return; }
                continue;
            }
            0x7105 => {
                g.tick(8);
                let v_t = g.b; g.cb_bit(6, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7108;
                if g.should_yield() { return; }
                continue;
            }
            0x7108 => {
                g.tick(12); g.set_de(0x7129);
                g.tick(12);
                g.pc = 0x711B;
                if g.should_yield() { return; }
                continue;
            }
            0x710D => {
                g.tick(8);
                let v_t = g.b; g.cb_bit(5, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7110;
                if g.should_yield() { return; }
                continue;
            }
            0x7110 => {
                g.tick(12); g.set_de(0x712D);
                g.tick(12);
                g.pc = 0x711B;
                if g.should_yield() { return; }
                continue;
            }
            0x7115 => {
                g.tick(8);
                let v_t = g.b; g.cb_bit(4, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7118;
                if g.should_yield() { return; }
                continue;
            }
            0x7118 => {
                g.tick(12); g.set_de(0x712F);
                g.pc = 0x711B;
                if g.should_yield() { return; }
            }
            0x711B => {
                g.tick(16); g.push16(0x711E); g.pc = 0x363D; return;
            }
            0x711E => {
                g.tick(8); g.a = 0xA8;
                g.tick(16); g.push16(0x7123); g.pc = 0x2238; return;
            }
            0x7123 => {
                g.tick(12); g.set_hl(0xCD60);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7131 => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7137;
                if g.should_yield() { return; }
                continue;
            }
            0x7137 => {
                g.tick(12); g.set_hl(0x60FB);
                g.tick(8); g.b = 0x1E;
                g.tick(16); g.push16(0x713F); g.pc = 0x3E84; return;
            }
            0x713F => {
                g.tick(16); g.push16(0x7142); g.pc = 0x4063; return;
            }
            0x7142 => {
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(16); g.push16(0x7148); g.pc = 0x7159; return;
            }
            0x7148 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD717);
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x7152); g.pc = 0x3555; return;
            }
            0x7152 => {
                g.tick(8); g.write8(g.hl(), 0x10);
                g.tick(8); g.a = 0xAC;
                g.tick(16);
                g.pc = 0x2238;
                return;
            }
            0x7159 => {
                g.tick(12); g.set_hl(0xCD60);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFD; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7161 => {
                g.tick(12); g.set_de(0xD162);
                g.tick(12); g.a = g.read8(0xCC49);
                g.tick(8); g.alu_and(0x0F);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x716E;
                    return;
                }
                g.tick(8);
                g.pc = 0x716B;
                if g.should_yield() { return; }
                continue;
            }
            0x716B => {
                g.tick(12); g.set_de(0xD89B);
                g.pc = 0x716E;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_03_716e(g: &mut Gb) {
    loop {
        match g.pc {
            0x716E => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.alu_cp(0x07);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7173;
                if g.should_yield() { return; }
                continue;
            }
            0x7173 => {
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.write8(0xFFE4, g.a);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x717C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x717B;
                if g.should_yield() { return; }
                continue;
            }
            0x717B => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x717C;
                if g.should_yield() { return; }
            }
            0x717C => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.a = 0xFF;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.set_hl(0xD272);
                g.tick(12); g.a = g.read8(0xCC49);
                g.tick(8); g.alu_and(0x0F);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7191;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x718E;
                if g.should_yield() { return; }
                continue;
            }
            0x718E => {
                g.tick(12); g.set_hl(0xD9AB);
                g.pc = 0x7191;
                if g.should_yield() { return; }
            }
            0x7191 => {
                g.tick(8); g.a = g.read8(0xFFE4);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(16); g.push16(0x7197); g.pc = 0x3A6A; return;
            }
            0x7197 => {
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(12); g.set_hl(0xD157);
                g.tick(12); g.set_bc(0x000B);
                g.tick(16); g.push16(0x71A2); g.pc = 0x00B1; return;
            }
            0x71A2 => {
                g.tick(12); g.a = g.read8(0xCC49);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x71BB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x71A8;
                if g.should_yield() { return; }
                continue;
            }
            0x71A8 => {
                g.tick(12); g.set_hl(0xD2B4);
                g.tick(8); g.a = g.read8(0xFFE4);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(16); g.push16(0x71B1); g.pc = 0x3A6A; return;
            }
            0x71B1 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xD07C, g.a);
                g.tick(8); g.a = 0x4E;
                g.tick(16); g.push16(0x71BB); g.pc = 0x3EB4; return;
            }
            0x71BB => {
                g.tick(12); g.set_hl(0xD16A);
                g.tick(12); g.a = g.read8(0xCC49);
                g.tick(8); g.alu_and(0x0F);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x71C8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x71C5;
                if g.should_yield() { return; }
                continue;
            }
            0x71C5 => {
                g.tick(12); g.set_hl(0xD8A3);
                g.pc = 0x71C8;
                if g.should_yield() { return; }
            }
            0x71C8 => {
                g.tick(8); g.a = g.read8(0xFFE4);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.set_bc(0x002C);
                g.tick(16); g.push16(0x71D1); g.pc = 0x3A74; return;
            }
            0x71D1 => {
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(16); g.push16(0x71DD); g.pc = 0x132F; return;
            }
            0x71DD => {
                g.tick(12); g.set_hl(0xD0B7);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xCC49);
                g.tick(8); g.alu_and(0x0F);
                g.tick(8); g.a = 0x98;
                g.tick(8); g.b = 0x88;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x722F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x71F0;
                if g.should_yield() { return; }
                continue;
            }
            0x71F0 => {
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(8); g.push16(g.de());
                g.tick(8); g.a = 0x3A;
                g.tick(16); g.push16(0x71FC); g.pc = 0x3EB4; return;
            }
            0x71FC => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x02;
                g.tick(12); g.set_hl(0xD2F6);
                g.tick(16); g.push16(0x720A); g.pc = 0x74EF; return;
            }
            0x720A => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xD152, g.a);
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x01;
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x7219); g.pc = 0x74EF; return;
            }
            0x7219 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(12); g.set_hl(0xD309);
                g.tick(16); g.push16(0x7220); g.pc = 0x74EF; return;
            }
            0x7220 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7252;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7228;
                if g.should_yield() { return; }
                continue;
            }
            0x7228 => {
                g.tick(16); g.push16(0x722B); g.pc = 0x3E6D; return;
            }
            0x722B => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(16); g.push16(0x722F); g.pc = 0x3E6D; return;
            }
            0x722F => {
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_bc(0x001B);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(12); g.set_bc(0xFFF4);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.a = 0x01;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(16); g.push16(0x7243); g.pc = 0x393F; return;
            }
            0x7243 => {
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12);
                g.pc = 0x7270;
                if g.should_yield() { return; }
                continue;
            }
            0x7252 => {
                g.tick(12); g.set_bc(0x001B);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.a = g.read8(0xCFF0);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xCFF1);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xCFE5);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xCFE6);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xCFE8);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.pc = 0x7270;
                if g.should_yield() { return; }
            }
            0x7270 => {
                g.tick(12); g.set_hl(0xD0BD);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.a = g.read8(0xCF90);
                g.tick(8); g.alu_cp(0x26);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7285;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7282;
                if g.should_yield() { return; }
                continue;
            }
            0x7282 => {
                g.tick(8); g.a = 0x60;
                g.tick(4); g.write8(g.de(), g.a);
                g.pc = 0x7285;
                if g.should_yield() { return; }
            }
            0x7285 => {
                g.tick(12); g.set_hl(0xD0C6);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.push16(g.de());
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.push16(g.de());
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCEE9, g.a);
                g.tick(8); g.a = 0x3E;
                g.tick(16); g.push16(0x72A2); g.pc = 0x3EB4; return;
            }
            0x72A2 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(12); g.a = g.read8(0xD358);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.a = g.read8(0xD359);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.push16(g.de());
                g.tick(12); g.a = g.read8(0xD126);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.set_hl(0x4DC0);
                g.tick(8); g.b = 0x16;
                g.tick(16); g.push16(0x72BA); g.pc = 0x3E84; return;
            }
            0x72BA => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.a = g.read8(0xFF96);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.b = 0x0A;
                g.pc = 0x72CA;
                if g.should_yield() { return; }
            }
            0x72CA => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x72CA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x72CF;
                if g.should_yield() { return; }
                continue;
            }
            0x72CF => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16); g.push16(0x72D5); g.pc = 0x72FC; return;
            }
            0x72D5 => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD126);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD056);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x72ED;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x72E1;
                if g.should_yield() { return; }
                continue;
            }
            0x72E1 => {
                g.tick(12); g.set_hl(0xCFF3);
                g.tick(12); g.set_bc(0x000A);
                g.tick(16); g.push16(0x72EA); g.pc = 0x00B1; return;
            }
            0x72EA => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12);
                g.pc = 0x72F7;
                return;
            }
            0x72ED => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0x0010);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.b = 0x00;
                g.tick(16); g.push16(0x72F7); g.pc = 0x392B; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

