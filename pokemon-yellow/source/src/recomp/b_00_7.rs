// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x00 (part 7).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_00_34c8(g: &mut Gb) {
    loop {
        match g.pc {
            0x34C8 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x34DF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x34CD;
                if g.should_yield() { return; }
                continue;
            }
            0x34CD => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xCD3D);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x34D9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x34D6;
                if g.should_yield() { return; }
                continue;
            }
            0x34D6 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x34C8;
                if g.should_yield() { return; }
                continue;
            }
            0x34D9 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x34C8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x34DD;
                if g.should_yield() { return; }
                continue;
            }
            0x34DD => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x34DF => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x34E1 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xC204);
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_sub(0x04);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_sub(0x04);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16);
                g.pc = 0x34C4;
                return;
            }
            0x34F9 => {
                g.tick(8); g.h = 0xC1;
                g.tick(12);
                g.pc = 0x34FF;
                if g.should_yield() { return; }
                continue;
            }
            0x34FD => {
                g.tick(8); g.h = 0xC2;
                g.pc = 0x34FF;
                if g.should_yield() { return; }
            }
            0x34FF => {
                g.tick(8); g.a = g.read8(0xFF8B);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3509 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCCD2, g.a);
                g.pc = 0x350D;
                if g.should_yield() { return; }
            }
            0x350D => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3528;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3512;
                if g.should_yield() { return; }
                continue;
            }
            0x3512 => {
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xCCD2);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(12); g.write8(0xCCD2, g.a);
                g.tick(8); g.a = g.read8(0xFF8B);
                g.tick(16); g.push16(0x3525); g.pc = 0x166E; return;
            }
            0x3525 => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12);
                g.pc = 0x350D;
                if g.should_yield() { return; }
                continue;
            }
            0x3528 => {
                g.tick(8); g.a = 0xFF;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xCCD2);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3530 => {
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x3534); g.pc = 0x354B; return;
            }
            0x3534 => {
                g.tick(8); g.write8(g.hl(), 0xFE);
                g.tick(16); g.push16(0x3539); g.pc = 0x3555; return;
            }
            0x3539 => {
                g.tick(8); g.a = g.read8(0xFF8D);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x353E => {
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x3542); g.pc = 0x354B; return;
            }
            0x3542 => {
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(16); g.push16(0x3547); g.pc = 0x3555; return;
            }
            0x3547 => {
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x354B => {
                g.tick(8); g.h = 0xC2;
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.alu_add(0x06);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3555 => {
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_hl(0xD4E3);
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3563 => {
                g.tick(16); g.push16(0x3566); g.pc = 0x35BB; return;
            }
            0x3566 => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3594;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x356C;
                if g.should_yield() { return; }
                continue;
            }
            0x356C => {
                g.tick(8); g.a = 0x0E;
                g.tick(16); g.push16(0x3571); g.pc = 0x35D9; return;
            }
            0x3571 => {
                g.tick(12); g.a = g.read8(0xD030);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.set_hl(0x5893);
                g.tick(12); g.set_bc(0x0005);
                g.tick(16); g.push16(0x357E); g.pc = 0x3A74; return;
            }
            0x357E => {
                g.tick(12); g.set_de(0xD032);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.set_de(0xD045);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(16); g.push16(0x3591); g.pc = 0x359E; return;
            }
            0x3591 => {
                g.tick(16);
                g.pc = 0x35E8;
                return;
            }
            0x3594 => {
                g.tick(12); g.set_hl(0xD032);
                g.tick(12); g.set_de(0x5A97);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x359E => {
                g.tick(12); g.a = g.read8(0xD030);
                g.tick(8); g.alu_cp(0x1E);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x35A4;
                if g.should_yield() { return; }
                continue;
            }
            0x35A4 => {
                g.tick(12); g.a = g.read8(0xD05C);
                g.tick(8); g.alu_cp(0x2A);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x35AA;
                if g.should_yield() { return; }
                continue;
            }
            0x35AA => {
                g.tick(12); g.set_de(0x7C81);
                g.tick(8); g.alu_cp(0x2E);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x35B4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x35B1;
                if g.should_yield() { return; }
                continue;
            }
            0x35B1 => {
                g.tick(12); g.set_de(0x7C81);
                g.pc = 0x35B4;
                if g.should_yield() { return; }
            }
            0x35B4 => {
                g.tick(12); g.set_hl(0xD032);
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x35BB => {
                g.tick(8); g.b = 0x3D;
                g.tick(12); g.set_hl(0x67A5);
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_35c3(g: &mut Gb) {
    loop {
        match g.pc {
            0x35C3 => {
                g.tick(12); g.set_de(0xD346);
                g.tick(12); g.set_hl(0xFF9F);
                g.tick(8); g.c = 0x03;
                g.tick(16);
                g.pc = 0x3A7B;
                return;
            }
            0x35CE => {
                g.tick(12); g.set_de(0xD5A3);
                g.tick(12); g.set_hl(0xFFA0);
                g.tick(8); g.c = 0x02;
                g.tick(16);
                g.pc = 0x3A7B;
                return;
            }
            0x35D9 => {
                g.tick(12); g.write8(0xCF09, g.a);
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(12); g.write8(0xCF08, g.a);
                g.tick(12); g.a = g.read8(0xCF09);
                g.tick(16); g.push16(0x35E7); g.pc = 0x3E7E; return;
            }
            0x35E7 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x35E8 => {
                g.tick(12); g.a = g.read8(0xCF08);
                g.tick(16); g.push16(0x35EE); g.pc = 0x3E7E; return;
            }
            0x35EE => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x35EF => {
                g.tick(16); g.push16(0x35F2); g.pc = 0x370F; return;
            }
            0x35F2 => {
                g.tick(16); g.push16(0x35F5); g.pc = 0x3602; return;
            }
            0x35F5 => {
                g.tick(12);
                g.pc = 0x362B;
                if g.should_yield() { return; }
                continue;
            }
            0x3602 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD12B, g.a);
                g.tick(12); g.set_hl(0xC43A);
                g.tick(12); g.set_bc(0x080F);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x360D => {
                g.tick(16); g.push16(0x3610); g.pc = 0x370F; return;
            }
            0x3610 => {
                g.tick(8); g.a = 0x06;
                g.tick(12); g.write8(0xD12B, g.a);
                g.tick(12); g.set_hl(0xC423);
                g.tick(12); g.set_bc(0x080C);
                g.tick(12);
                g.pc = 0x362B;
                if g.should_yield() { return; }
                continue;
            }
            0x362B => {
                g.tick(8); g.a = 0x14;
                g.tick(12); g.write8(0xD124, g.a);
                g.tick(16); g.push16(0x3633); g.pc = 0x3010; return;
            }
            0x3633 => {
                g.tick(16);
                g.pc = 0x371B;
                return;
            }
            0x3636 => {
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x3638;
                if g.should_yield() { return; }
                continue;
            }
            0x3638 => {
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(8); g.alu_add(0x01);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x363D => {
                g.tick(16); g.push16(0x3640); g.pc = 0x353E; return;
            }
            0x3640 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x3645); g.pc = 0x354B; return;
            }
            0x3645 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xCC5B);
                g.tick(8); g.c = 0x00;
                g.pc = 0x364C;
                if g.should_yield() { return; }
            }
            0x364C => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x364C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3654;
                if g.should_yield() { return; }
                continue;
            }
            0x3654 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xCF0F, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD3B, g.a);
                g.tick(12); g.write8(0xCCD3, g.a);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(12); g.write8(0xCD3A, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x366E => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xFFE7);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3681;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3678;
                if g.should_yield() { return; }
                continue;
            }
            0x3678 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.pc = 0x3679;
                if g.should_yield() { return; }
            }
            0x3679 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x3681;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x367C;
                if g.should_yield() { return; }
                continue;
            }
            0x367C => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(12);
                g.pc = 0x3679;
                if g.should_yield() { return; }
                continue;
            }
            0x3681 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3683 => {
                g.tick(8); g.a = g.read8(0xFF40);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3697;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3689;
                if g.should_yield() { return; }
                continue;
            }
            0x3689 => {
                g.tick(12); g.set_hl(0x4600);
                g.tick(12); g.set_de(0x8800);
                g.tick(12); g.set_bc(0x0400);
                g.tick(8); g.a = 0x04;
                g.tick(16);
                g.pc = 0x15D4;
                return;
            }
            0x3697 => {
                g.tick(12); g.set_de(0x4600);
                g.tick(12); g.set_hl(0x8800);
                g.tick(12); g.set_bc(0x0480);
                g.tick(16);
                g.pc = 0x1636;
                return;
            }
            0x36A3 => {
                g.tick(8); g.a = g.read8(0xFF40);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x36B7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x36A9;
                if g.should_yield() { return; }
                continue;
            }
            0x36A9 => {
                g.tick(12); g.set_hl(0x4E18);
                g.tick(12); g.set_de(0x9600);
                g.tick(12); g.set_bc(0x0200);
                g.tick(8); g.a = 0x04;
                g.tick(16);
                g.pc = 0x009D;
                return;
            }
            0x36B7 => {
                g.tick(12); g.set_de(0x4E18);
                g.tick(12); g.set_hl(0x9600);
                g.tick(12); g.set_bc(0x0420);
                g.tick(16);
                g.pc = 0x15FE;
                return;
            }
            0x36C3 => {
                g.tick(8); g.a = g.read8(0xFF40);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x36D7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x36C9;
                if g.should_yield() { return; }
                continue;
            }
            0x36C9 => {
                g.tick(12); g.set_hl(0x4A20);
                g.tick(12); g.set_de(0x9620);
                g.tick(12); g.set_bc(0x01E0);
                g.tick(8); g.a = 0x04;
                g.tick(16);
                g.pc = 0x009D;
                return;
            }
            0x36D7 => {
                g.tick(12); g.set_de(0x4A20);
                g.tick(12); g.set_hl(0x9620);
                g.tick(12); g.set_bc(0x041E);
                g.tick(16);
                g.pc = 0x15FE;
                return;
            }
            0x36E3 => {
                g.tick(12); g.set_hl(0xD0AA);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x23F8;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_36ec(g: &mut Gb) {
    loop {
        match g.pc {
            0x36EC => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_de(0xCD81);
                g.tick(12); g.set_bc(0x0168);
                g.tick(16);
                g.pc = 0x00B1;
                return;
            }
            0x36F8 => {
                g.tick(16); g.push16(0x36FB); g.pc = 0x3700; return;
            }
            0x36FB => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3700 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.set_hl(0xCD81);
                g.tick(12); g.set_de(0xC3A0);
                g.tick(12); g.set_bc(0x0168);
                g.tick(16);
                g.pc = 0x00B1;
                return;
            }
            0x370F => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_de(0xC508);
                g.tick(12); g.set_bc(0x0168);
                g.tick(16);
                g.pc = 0x00B1;
                return;
            }
            0x371B => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.set_hl(0xC508);
                g.tick(12); g.set_de(0xC3A0);
                g.tick(12); g.set_bc(0x0168);
                g.tick(16); g.push16(0x372A); g.pc = 0x00B1; return;
            }
            0x372A => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x372F => {
                g.tick(16); g.push16(0x3732); g.pc = 0x1E64; return;
            }
            0x3732 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x372F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3735;
                if g.should_yield() { return; }
                continue;
            }
            0x3735 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3736 => {
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x373A); g.pc = 0x373E; return;
            }
            0x373A => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16);
                g.pc = 0x2238;
                return;
            }
            0x373E => {
                g.tick(12); g.a = g.read8(0xD082);
                g.tick(8); g.alu_and(0x80);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x3744;
                if g.should_yield() { return; }
                continue;
            }
            0x3744 => {
                g.tick(8); g.push16(g.hl());
                g.pc = 0x3745;
                if g.should_yield() { return; }
            }
            0x3745 => {
                g.tick(12); g.set_hl(0xC02A);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3745;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3752;
                if g.should_yield() { return; }
                continue;
            }
            0x3752 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3762 => {
                g.tick(12); g.a = g.read8(0xD0B4);
                g.tick(12); g.write8(0xD11D, g.a);
                g.tick(8); g.alu_cp(0xC4);
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x2EE8;
                    return;
                }
                g.tick(12);
                g.pc = 0x376D;
                if g.should_yield() { return; }
                continue;
            }
            0x376D => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.de());
                g.tick(12); g.a = g.read8(0xD0B5);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3784;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3779;
                if g.should_yield() { return; }
                continue;
            }
            0x3779 => {
                g.tick(16); g.push16(0x377C); g.pc = 0x2E93; return;
            }
            0x377C => {
                g.tick(12); g.set_hl(0x000B);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(12);
                g.pc = 0x37C2;
                if g.should_yield() { return; }
                continue;
            }
            0x3784 => {
                g.tick(12); g.a = g.read8(0xD0B6);
                g.tick(16); g.push16(0x378A); g.pc = 0x3E7E; return;
            }
            0x378A => {
                g.tick(12); g.a = g.read8(0xD0B5);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x3795;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3794;
                if g.should_yield() { return; }
                continue;
            }
            0x3794 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x3795;
                if g.should_yield() { return; }
            }
            0x3795 => {
                g.tick(12); g.set_hl(0x3754);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFF95, g.a);
                g.tick(8); g.a = g.read8(0xFF95);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.a = g.read8(0xFF96);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD0B4);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.c = 0x00;
                g.pc = 0x37AB;
                if g.should_yield() { return; }
            }
            0x37AB => {
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.pc = 0x37AD;
                if g.should_yield() { return; }
            }
            0x37AD => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x50);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x37AD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x37B2;
                if g.should_yield() { return; }
                continue;
            }
            0x37B2 => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x37AB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x37B7;
                if g.should_yield() { return; }
                continue;
            }
            0x37B7 => {
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(12); g.set_de(0xCD6D);
                g.tick(12); g.set_bc(0x0014);
                g.tick(16); g.push16(0x37C2); g.pc = 0x00B1; return;
            }
            0x37C2 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(12); g.write8(0xCF8C, g.a);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(12); g.write8(0xCF8D, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x37D1); g.pc = 0x3E7E; return;
            }
            0x37D1 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x37D2 => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xCF93);
                g.tick(8); g.alu_cp(0x01);
                g.tick(8); g.a = 0x01;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x37E0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x37DE;
                if g.should_yield() { return; }
                continue;
            }
            0x37DE => {
                g.tick(8); g.a = 0x0F;
                g.pc = 0x37E0;
                if g.should_yield() { return; }
            }
            0x37E0 => {
                g.tick(16); g.push16(0x37E3); g.pc = 0x3E7E; return;
            }
            0x37E3 => {
                g.tick(12); g.set_hl(0xCF8E);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xCF90);
                g.pc = 0x37EC;
                if g.should_yield() { return; }
            }
            0x37EA => {
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(8); g.push16(0x37EC); g.pc = 0x0008; return;
            }
            0x37EC => {
                g.tick(8); g.alu_cp(0xC4);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x3803;
                    return;
                }
                g.tick(8);
                g.pc = 0x37F0;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_37f0(g: &mut Gb) {
    loop {
        match g.pc {
            0x37F0 => {
                g.tick(12); g.set_bc(0x0003);
                g.pc = 0x37F3;
                if g.should_yield() { return; }
            }
            0x37F3 => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x37F3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x37F7;
                if g.should_yield() { return; }
                continue;
            }
            0x37F7 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(12);
                g.pc = 0x380B;
                if g.should_yield() { return; }
                continue;
            }
            0x3803 => {
                g.tick(8); g.a = 0x3D;
                g.tick(16); g.push16(0x3808); g.pc = 0x3E7E; return;
            }
            0x3808 => {
                g.tick(16); g.push16(0x380B); g.pc = 0x65D4; return;
            }
            0x380B => {
                g.tick(12); g.set_de(0xFF8B);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x3812); g.pc = 0x3E7E; return;
            }
            0x3812 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3813 => {
                g.tick(12); g.set_hl(0xCF4A);
                g.pc = 0x3816;
                if g.should_yield() { return; }
            }
            0x3816 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x50);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3816;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x381D;
                if g.should_yield() { return; }
                continue;
            }
            0x381D => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x381E => {
                g.tick(16); g.push16(0x3821); g.pc = 0x01B9; return;
            }
            0x3821 => {
                g.tick(8); g.a = g.read8(0xFFB7);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.a = g.read8(0xFFB3);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x382A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3828;
                if g.should_yield() { return; }
                continue;
            }
            0x3828 => {
                g.tick(8); g.a = g.read8(0xFFB4);
                g.pc = 0x382A;
                if g.should_yield() { return; }
            }
            0x382A => {
                g.tick(8); g.write8(0xFFB5, g.a);
                g.tick(8); g.a = g.read8(0xFFB3);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3836;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3831;
                if g.should_yield() { return; }
                continue;
            }
            0x3831 => {
                g.tick(8); g.a = 0x1E;
                g.tick(8); g.write8(0xFFD5, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3836 => {
                g.tick(8); g.a = g.read8(0xFFD5);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x383F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x383B;
                if g.should_yield() { return; }
                continue;
            }
            0x383B => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB5, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x383F => {
                g.tick(8); g.a = g.read8(0xFFB4);
                g.tick(8); g.alu_and(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x384D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3845;
                if g.should_yield() { return; }
                continue;
            }
            0x3845 => {
                g.tick(8); g.a = g.read8(0xFFB6);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x384D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x384A;
                if g.should_yield() { return; }
                continue;
            }
            0x384A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB5, g.a);
                g.pc = 0x384D;
                if g.should_yield() { return; }
            }
            0x384D => {
                g.tick(8); g.a = 0x05;
                g.tick(8); g.write8(0xFFD5, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3852 => {
                g.tick(8); g.a = g.read8(0xFF8B);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(8); g.a = 0x06;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.pc = 0x385F;
                if g.should_yield() { return; }
            }
            0x385F => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xD09A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3872;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3866;
                if g.should_yield() { return; }
                continue;
            }
            0x3866 => {
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0x5753);
                g.tick(8); g.b = 0x1C;
                g.tick(16); g.push16(0x3870); g.pc = 0x3E84; return;
            }
            0x3870 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.pc = 0x3872;
                if g.should_yield() { return; }
            }
            0x3872 => {
                g.tick(12); g.set_hl(0xC4F2);
                g.tick(16); g.push16(0x3878); g.pc = 0x3BF1; return;
            }
            0x3878 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16); g.push16(0x387C); g.pc = 0x381E; return;
            }
            0x387C => {
                g.tick(8); g.a = 0x2D;
                g.tick(16); g.push16(0x3881); g.pc = 0x3EB4; return;
            }
            0x3881 => {
                g.tick(8); g.a = g.read8(0xFFB5);
                g.tick(8); g.alu_and(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x385F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3887;
                if g.should_yield() { return; }
                continue;
            }
            0x3887 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x388E => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x38A0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3895;
                if g.should_yield() { return; }
                continue;
            }
            0x3895 => {
                g.tick(16); g.push16(0x3898); g.pc = 0x3852; return;
            }
            0x3898 => {
                g.tick(16); g.push16(0x389B); g.pc = 0x373E; return;
            }
            0x389B => {
                g.tick(8); g.a = 0x90;
                g.tick(16);
                g.pc = 0x2238;
                return;
            }
            0x38A0 => {
                g.tick(8); g.c = 0x41;
                g.tick(16);
                g.pc = 0x372F;
                return;
            }
            0x38A5 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0x660E);
                g.pc = 0x38AA;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_38aa(g: &mut Gb) {
    loop {
        match g.pc {
            0x38AA => {
                g.tick(8); g.b = 0x3D;
                g.tick(16); g.push16(0x38AF); g.pc = 0x3E84; return;
            }
            0x38AF => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x38B2 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x3D;
                g.tick(16); g.push16(0x38BD); g.pc = 0x3E7E; return;
            }
            0x38BD => {
                g.tick(16); g.push16(0x38C0); g.pc = 0x6672; return;
            }
            0x38C0 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x38C4); g.pc = 0x3E7E; return;
            }
            0x38C4 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x38C8 => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x38CE;
                if g.should_yield() { return; }
                continue;
            }
            0x38CE => {
                g.tick(12); g.a = g.read8(0xD357);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x38D4;
                if g.should_yield() { return; }
                continue;
            }
            0x38D4 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.a = g.read8(0xD357);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x38E7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x38DE;
                if g.should_yield() { return; }
                continue;
            }
            0x38DE => {
                g.tick(12); g.a = g.read8(0xD354);
                g.tick(8); g.alu_and(0x0F);
                g.tick(8); g.write8(0xFFD5, g.a);
                g.tick(12);
                g.pc = 0x38EB;
                if g.should_yield() { return; }
                continue;
            }
            0x38E7 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFD5, g.a);
                g.pc = 0x38EB;
                if g.should_yield() { return; }
            }
            0x38EB => {
                g.tick(16); g.push16(0x38EE); g.pc = 0x01B9; return;
            }
            0x38EE => {
                g.tick(8); g.a = g.read8(0xFFB4);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x38F6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x38F4;
                if g.should_yield() { return; }
                continue;
            }
            0x38F4 => {
                g.tick(12);
                g.pc = 0x38FA;
                if g.should_yield() { return; }
                continue;
            }
            0x38F6 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x38FF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x38FA;
                if g.should_yield() { return; }
                continue;
            }
            0x38FA => {
                g.tick(16); g.push16(0x38FD); g.pc = 0x1E64; return;
            }
            0x38FD => {
                g.tick(12);
                g.pc = 0x3904;
                if g.should_yield() { return; }
                continue;
            }
            0x38FF => {
                g.tick(8); g.a = g.read8(0xFFD5);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x38EB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3904;
                if g.should_yield() { return; }
                continue;
            }
            0x3904 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.pc = 0x3905;
                if g.should_yield() { return; }
            }
            0x3905 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3908 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3908;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x390F;
                if g.should_yield() { return; }
                continue;
            }
            0x390F => {
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3908;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3913;
                if g.should_yield() { return; }
                continue;
            }
            0x3913 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3914 => {
                g.tick(12); g.set_hl(0x7A0F);
                g.tick(8); g.b = 0x01;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x391C => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.b = 0x03;
                g.tick(12); g.set_hl(0x7161);
                g.tick(16); g.push16(0x3927); g.pc = 0x3E84; return;
            }
            0x3927 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x392B => {
                g.tick(8); g.c = 0x00;
                g.pc = 0x392D;
                if g.should_yield() { return; }
            }
            0x392D => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(16); g.push16(0x3931); g.pc = 0x393F; return;
            }
            0x3931 => {
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x05);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x392D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x393E;
                if g.should_yield() { return; }
                continue;
            }
            0x393E => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x393F => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD0B7);
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.push16(g.hl());
                g.tick(8);
                let v_r = g.cb_sla(g.c); g.c = v_r;
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3974;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3955;
                if g.should_yield() { return; }
                continue;
            }
            0x3955 => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.pc = 0x3956;
                if g.should_yield() { return; }
            }
            0x3956 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3974;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3961;
                if g.should_yield() { return; }
                continue;
            }
            0x3961 => {
                g.tick(8); g.write8(0xFF98, g.a);
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(16); g.push16(0x3968); g.pc = 0x38A5; return;
            }
            0x3968 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_t = g.d; g.alu_sbc(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x3956;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3974;
                if g.should_yield() { return; }
                continue;
            }
            0x3974 => {
                g.tick(8);
                let v_r = g.cb_srl(g.c); g.c = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_bc(0x000B);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x39B4;
                    return;
                }
                g.tick(8);
                g.pc = 0x3982;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_3982(g: &mut Gb) {
    loop {
        match g.pc {
            0x3982 => {
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x39BB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3986;
                if g.should_yield() { return; }
                continue;
            }
            0x3986 => {
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x39C0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x398A;
                if g.should_yield() { return; }
                continue;
            }
            0x398A => {
                g.tick(8); g.alu_cp(0x05);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x39C8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x398E;
                if g.should_yield() { return; }
                continue;
            }
            0x398E => {
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x01);
                g.tick(8);
                let v_r = g.cb_sla(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_sla(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_sla(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_and(0x01);
                g.tick(8);
                let v_r = g.cb_sla(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_sla(g.a); g.a = v_r;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x01);
                g.tick(8);
                let v_r = g.cb_sla(g.a); g.a = v_r;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x01);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(12);
                g.pc = 0x39CC;
                if g.should_yield() { return; }
                continue;
            }
            0x39B4 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x0F);
                g.tick(12);
                g.pc = 0x39CC;
                if g.should_yield() { return; }
                continue;
            }
            0x39BB => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x0F);
                g.tick(12);
                g.pc = 0x39CC;
                if g.should_yield() { return; }
                continue;
            }
            0x39C0 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x0F);
                g.tick(12);
                g.pc = 0x39CC;
                if g.should_yield() { return; }
                continue;
            }
            0x39C8 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x0F);
                g.pc = 0x39CC;
                if g.should_yield() { return; }
            }
            0x39CC => {
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x39D3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x39D2;
                if g.should_yield() { return; }
                continue;
            }
            0x39D2 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x39D3;
                if g.should_yield() { return; }
            }
            0x39D3 => {
                g.tick(8);
                let v_r = g.cb_sla(g.e); g.e = v_r;
                g.tick(8);
                let v_r = g.cb_rl(g.d); g.d = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.b); g.b = v_r;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x39E0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x39DF;
                if g.should_yield() { return; }
                continue;
            }
            0x39DF => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x39E0;
                if g.should_yield() { return; }
            }
            0x39E0 => {
                g.tick(8); g.write8(0xFF98, g.a);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(12); g.a = g.read8(0xD126);
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(16); g.push16(0x39F0); g.pc = 0x38A5; return;
            }
            0x39F0 => {
                g.tick(8); g.a = g.read8(0xFF96);
                g.tick(8); g.write8(0xFF95, g.a);
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(8); g.a = 0x64;
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(8); g.a = 0x03;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(16); g.push16(0x3A06); g.pc = 0x38B2; return;
            }
            0x3A06 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x01);
                g.tick(8); g.a = 0x05;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3A1F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3A0D;
                if g.should_yield() { return; }
                continue;
            }
            0x3A0D => {
                g.tick(12); g.a = g.read8(0xD126);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(8); g.write8(0xFF98, g.a);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x3A1D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3A18;
                if g.should_yield() { return; }
                continue;
            }
            0x3A18 => {
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF97, g.a);
                g.pc = 0x3A1D;
                if g.should_yield() { return; }
            }
            0x3A1D => {
                g.tick(8); g.a = 0x0A;
                g.pc = 0x3A1F;
                if g.should_yield() { return; }
            }
            0x3A1F => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(8); g.write8(0xFF98, g.a);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x3A2C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3A27;
                if g.should_yield() { return; }
                continue;
            }
            0x3A27 => {
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF97, g.a);
                g.pc = 0x3A2C;
                if g.should_yield() { return; }
            }
            0x3A2C => {
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x3A3C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3A32;
                if g.should_yield() { return; }
                continue;
            }
            0x3A32 => {
                g.tick(8); g.alu_cp(0x03);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x3A44;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3A36;
                if g.should_yield() { return; }
                continue;
            }
            0x3A36 => {
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(8); g.alu_cp(0xE8);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x3A44;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3A3C;
                if g.should_yield() { return; }
                continue;
            }
            0x3A3C => {
                g.tick(8); g.a = 0x03;
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(8); g.a = 0xE7;
                g.tick(8); g.write8(0xFF98, g.a);
                g.pc = 0x3A44;
                if g.should_yield() { return; }
            }
            0x3A44 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3A48 => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x03;
                g.tick(16); g.push16(0x3A50); g.pc = 0x3E7E; return;
            }
            0x3A50 => {
                g.tick(16); g.push16(0x3A53); g.pc = 0x7323; return;
            }
            0x3A53 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(16); g.push16(0x3A58); g.pc = 0x3E7E; return;
            }
            0x3A58 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3A59 => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x03;
                g.tick(16); g.push16(0x3A61); g.pc = 0x3E7E; return;
            }
            0x3A61 => {
                g.tick(16); g.push16(0x3A64); g.pc = 0x73A4; return;
            }
            0x3A64 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(16); g.push16(0x3A69); g.pc = 0x3E7E; return;
            }
            0x3A69 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3A6A => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x3A6C;
                if g.should_yield() { return; }
                continue;
            }
            0x3A6C => {
                g.tick(12); g.set_bc(0x000B);
                g.pc = 0x3A6F;
                if g.should_yield() { return; }
            }
            0x3A6F => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3A6F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3A73;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_3a73(g: &mut Gb) {
    loop {
        match g.pc {
            0x3A73 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3A74 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x3A76;
                if g.should_yield() { return; }
                continue;
            }
            0x3A76 => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3A76;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3A7A;
                if g.should_yield() { return; }
                continue;
            }
            0x3A7A => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3A7B => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x3A7E;
                if g.should_yield() { return; }
                continue;
            }
            0x3A7E => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3A7B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3A83;
                if g.should_yield() { return; }
                continue;
            }
            0x3A83 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3A84 => {
                g.tick(8); g.h = 0xC3;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(16); g.push16(0x3A8C); g.pc = 0x3AA0; return;
            }
            0x3A8C => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.a = 0x08;
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(16); g.push16(0x3A94); g.pc = 0x3AA0; return;
            }
            0x3A94 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.a = 0x08;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(16); g.push16(0x3A9C); g.pc = 0x3AA0; return;
            }
            0x3A9C => {
                g.tick(8); g.a = 0x08;
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x3AA0;
                if g.should_yield() { return; }
            }
            0x3AA0 => {
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.c; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3AAB => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD09A, g.a);
                g.pc = 0x3AAF;
                if g.should_yield() { return; }
            }
            0x3AAF => {
                g.tick(8); g.a = g.read8(0xFF8B);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(8); g.a = 0x06;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.pc = 0x3ABC;
                if g.should_yield() { return; }
            }
            0x3ABC => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD08A, g.a);
                g.tick(16); g.push16(0x3AC3); g.pc = 0x3B6D; return;
            }
            0x3AC3 => {
                g.tick(16); g.push16(0x3AC6); g.pc = 0x3DDB; return;
            }
            0x3AC6 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xD09A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3AD5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3ACD;
                if g.should_yield() { return; }
                continue;
            }
            0x3ACD => {
                g.tick(8); g.b = 0x1C;
                g.tick(12); g.set_hl(0x578C);
                g.tick(16); g.push16(0x3AD5); g.pc = 0x3E84; return;
            }
            0x3AD5 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16); g.push16(0x3AD9); g.pc = 0x381E; return;
            }
            0x3AD9 => {
                g.tick(8); g.a = g.read8(0xFFB5);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3AF9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3ADE;
                if g.should_yield() { return; }
                continue;
            }
            0x3ADE => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xC48E);
                g.tick(16); g.push16(0x3AE5); g.pc = 0x3BF1; return;
            }
            0x3AE5 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xCC34);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3AEE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3AEC;
                if g.should_yield() { return; }
                continue;
            }
            0x3AEC => {
                g.tick(12);
                g.pc = 0x3AC6;
                if g.should_yield() { return; }
                continue;
            }
            0x3AEE => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC4A, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3AF9 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC4B, g.a);
                g.tick(8); g.a = g.read8(0xFFB5);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3B3D;
                    return;
                }
                g.tick(8);
                g.pc = 0x3B04;
                if g.should_yield() { return; }
                continue;
            }
            0x3B04 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3B22;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3B08;
                if g.should_yield() { return; }
                continue;
            }
            0x3B08 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3B14;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3B0E;
                if g.should_yield() { return; }
                continue;
            }
            0x3B0E => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(12);
                g.pc = 0x3B3D;
                return;
            }
            0x3B14 => {
                g.tick(12); g.a = g.read8(0xCC4A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3B65;
                    return;
                }
                g.tick(8);
                g.pc = 0x3B1A;
                if g.should_yield() { return; }
                continue;
            }
            0x3B1A => {
                g.tick(12); g.a = g.read8(0xCC28);
                g.tick(12); g.write8(0xCC26, g.a);
                g.tick(12);
                g.pc = 0x3B3D;
                return;
            }
            0x3B22 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3B3D;
                    return;
                }
                g.tick(8);
                g.pc = 0x3B26;
                if g.should_yield() { return; }
                continue;
            }
            0x3B26 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xCC28);
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x3B39;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3B31;
                if g.should_yield() { return; }
                continue;
            }
            0x3B27 => {
                g.tick(8); g.h = 0xCC;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xCC28);
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x3B39;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3B31;
                if g.should_yield() { return; }
                continue;
            }
            0x3B31 => {
                g.tick(12); g.a = g.read8(0xCC4A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3B65;
                    return;
                }
                g.tick(8);
                g.pc = 0x3B37;
                if g.should_yield() { return; }
                continue;
            }
            0x3B37 => {
                g.tick(8); g.c = 0x00;
                g.pc = 0x3B39;
                if g.should_yield() { return; }
            }
            0x3B39 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xCC26, g.a);
                g.pc = 0x3B3D;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_3b3d(g: &mut Gb) {
    loop {
        match g.pc {
            0x3B3D => {
                g.tick(12); g.a = g.read8(0xCC29);
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x3ABC;
                    return;
                }
                g.tick(12);
                g.pc = 0x3B44;
                if g.should_yield() { return; }
                continue;
            }
            0x3B44 => {
                g.tick(8); g.a = g.read8(0xFFB5);
                g.tick(8); g.alu_and(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3B58;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3B4A;
                if g.should_yield() { return; }
                continue;
            }
            0x3B4A => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xCD60);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3B58;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3B53;
                if g.should_yield() { return; }
                continue;
            }
            0x3B53 => {
                g.tick(8); g.a = 0x90;
                g.tick(16); g.push16(0x3B58); g.pc = 0x2238; return;
            }
            0x3B58 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCC4A, g.a);
                g.tick(8); g.a = g.read8(0xFFB5);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3B65 => {
                g.tick(12); g.a = g.read8(0xCC37);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3B3D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3B6B;
                if g.should_yield() { return; }
                continue;
            }
            0x3B6B => {
                g.tick(12);
                g.pc = 0x3B44;
                if g.should_yield() { return; }
                continue;
            }
            0x3B6D => {
                g.tick(12); g.a = g.read8(0xCC24);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3B7D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3B73;
                if g.should_yield() { return; }
                continue;
            }
            0x3B73 => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_bc(0x0014);
                g.pc = 0x3B79;
                if g.should_yield() { return; }
            }
            0x3B79 => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3B79;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3B7D;
                if g.should_yield() { return; }
                continue;
            }
            0x3B7D => {
                g.tick(12); g.a = g.read8(0xCC25);
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xCC2A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3B9D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3B8B;
                if g.should_yield() { return; }
                continue;
            }
            0x3B8B => {
                g.tick(12); g.set_bc(0x0028);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = g.read8(0xFFFA);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3B98;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3B95;
                if g.should_yield() { return; }
                continue;
            }
            0x3B95 => {
                g.tick(12); g.set_bc(0x0014);
                g.pc = 0x3B98;
                if g.should_yield() { return; }
            }
            0x3B98 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.pc = 0x3B99;
                if g.should_yield() { return; }
            }
            0x3B99 => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3B99;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3B9D;
                if g.should_yield() { return; }
                continue;
            }
            0x3B9D => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xED);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3BA6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3BA2;
                if g.should_yield() { return; }
                continue;
            }
            0x3BA2 => {
                g.tick(12); g.a = g.read8(0xCC27);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x3BA6;
                if g.should_yield() { return; }
            }
            0x3BA6 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3BBF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3BAD;
                if g.should_yield() { return; }
                continue;
            }
            0x3BAD => {
                g.tick(12); g.set_bc(0x0028);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = g.read8(0xFFFA);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3BBA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3BB7;
                if g.should_yield() { return; }
                continue;
            }
            0x3BB7 => {
                g.tick(12); g.set_bc(0x0014);
                g.pc = 0x3BBA;
                if g.should_yield() { return; }
            }
            0x3BBA => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.pc = 0x3BBB;
                if g.should_yield() { return; }
            }
            0x3BBB => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3BBB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3BBF;
                if g.should_yield() { return; }
                continue;
            }
            0x3BBF => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xED);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3BC7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3BC4;
                if g.should_yield() { return; }
                continue;
            }
            0x3BC4 => {
                g.tick(12); g.write8(0xCC27, g.a);
                g.pc = 0x3BC7;
                if g.should_yield() { return; }
            }
            0x3BC7 => {
                g.tick(8); g.a = 0xED;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xCC30, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xCC31, g.a);
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(12); g.write8(0xCC2A, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3BD9 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCC30);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xCC31);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.write8(g.hl(), 0xEC);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3BE6 => {
                g.tick(12); g.a = g.read8(0xCC30);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xCC31);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.write8(g.hl(), 0x7F);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3BF1 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = 0xEE;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x3C10;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x3BF8;
                if g.should_yield() { return; }
                continue;
            }
            0x3BF8 => {
                g.tick(8); g.a = g.read8(0xFF8B);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF8B, g.a);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x3BFE;
                if g.should_yield() { return; }
                continue;
            }
            0x3BFE => {
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF8C, g.a);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x3C04;
                if g.should_yield() { return; }
                continue;
            }
            0x3C04 => {
                g.tick(8); g.a = 0x7F;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0xFF;
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(8); g.a = 0x06;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3C10 => {
                g.tick(8); g.a = g.read8(0xFF8B);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x3C14;
                if g.should_yield() { return; }
                continue;
            }
            0x3C14 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF8B, g.a);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x3C18;
                if g.should_yield() { return; }
                continue;
            }
            0x3C18 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF8C, g.a);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x3C21;
                if g.should_yield() { return; }
                continue;
            }
            0x3C21 => {
                g.tick(8); g.a = 0x06;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(8); g.a = 0xEE;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x3C29 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12);
                g.pc = 0x3C2E;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

