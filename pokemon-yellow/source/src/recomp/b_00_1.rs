// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x00 (part 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_00_06ef(g: &mut Gb) {
    loop {
        match g.pc {
            0x06EF => {
                g.tick(12); g.a = g.read8(0xD366);
                g.tick(8); g.alu_cp(0x16);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0705;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x06F6;
                if g.should_yield() { return; }
                continue;
            }
            0x06F6 => {
                g.tick(8); g.alu_cp(0x0F);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0705;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x06FA;
                if g.should_yield() { return; }
                continue;
            }
            0x06FA => {
                g.tick(12); g.a = g.read8(0xC448);
                g.tick(8); g.alu_cp(0x0B);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0705;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0701;
                if g.should_yield() { return; }
                continue;
            }
            0x0701 => {
                g.tick(8); g.a = 0xAD;
                g.tick(12);
                g.pc = 0x0707;
                if g.should_yield() { return; }
                continue;
            }
            0x0702 => {
                g.tick(4); let v_t = g.l; g.alu_xor(v_t);
                g.tick(12);
                g.pc = 0x0707;
                if g.should_yield() { return; }
                continue;
            }
            0x0705 => {
                g.tick(8); g.a = 0xB5;
                g.pc = 0x0707;
                if g.should_yield() { return; }
            }
            0x0707 => {
                g.tick(16); g.push16(0x070A); g.pc = 0x2238; return;
            }
            0x070A => {
                g.tick(12); g.a = g.read8(0xD35C);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x070F;
                if g.should_yield() { return; }
                continue;
            }
            0x070F => {
                g.tick(16);
                g.pc = 0x1EB6;
                return;
            }
            0x0712 => {
                g.tick(12); g.a = g.read8(0xD366);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x0717;
                if g.should_yield() { return; }
                continue;
            }
            0x0717 => {
                g.tick(8); g.alu_cp(0x17);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x071A => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0x61);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0743;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0721;
                if g.should_yield() { return; }
                continue;
            }
            0x0721 => {
                g.tick(8); g.alu_cp(0xC7);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0748;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0725;
                if g.should_yield() { return; }
                continue;
            }
            0x0725 => {
                g.tick(8); g.alu_cp(0xC8);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0748;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0729;
                if g.should_yield() { return; }
                continue;
            }
            0x0729 => {
                g.tick(8); g.alu_cp(0xCA);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0748;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x072D;
                if g.should_yield() { return; }
                continue;
            }
            0x072D => {
                g.tick(8); g.alu_cp(0x52);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0748;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0731;
                if g.should_yield() { return; }
                continue;
            }
            0x0731 => {
                g.tick(12); g.a = g.read8(0xD366);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0748;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0737;
                if g.should_yield() { return; }
                continue;
            }
            0x0737 => {
                g.tick(8); g.alu_cp(0x0D);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0748;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x073B;
                if g.should_yield() { return; }
                continue;
            }
            0x073B => {
                g.tick(8); g.alu_cp(0x0E);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0748;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x073F;
                if g.should_yield() { return; }
                continue;
            }
            0x073F => {
                g.tick(8); g.alu_cp(0x17);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0748;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0743;
                if g.should_yield() { return; }
                continue;
            }
            0x0743 => {
                g.tick(12); g.set_hl(0x4148);
                g.tick(12);
                g.pc = 0x074B;
                if g.should_yield() { return; }
                continue;
            }
            0x0748 => {
                g.tick(12); g.set_hl(0x4197);
                g.pc = 0x074B;
                if g.should_yield() { return; }
            }
            0x074B => {
                g.tick(8); g.b = 0x03;
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x0750 => {
                g.tick(8); g.b = 0x03;
                g.tick(12); g.set_hl(0x40A6);
                g.tick(16); g.push16(0x0758); g.pc = 0x3E84; return;
            }
            0x0758 => {
                g.tick(12); g.a = g.read8(0xD35C);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x1EBD;
                    return;
                }
                g.tick(12);
                g.pc = 0x075F;
                if g.should_yield() { return; }
                continue;
            }
            0x075F => {
                g.tick(16);
                g.pc = 0x1E6F;
                return;
            }
            0x0762 => {
                g.tick(16); g.push16(0x0765); g.pc = 0x1EB6; return;
            }
            0x0765 => {
                g.tick(8); g.a = 0x08;
                g.tick(16); g.push16(0x076A); g.pc = 0x0785; return;
            }
            0x076A => {
                g.tick(12); g.set_hl(0xD72D);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x0774); g.pc = 0x3E7E; return;
            }
            0x0774 => {
                g.tick(12); g.set_hl(0x4274);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x077C); g.pc = 0x3E84; return;
            }
            0x077C => {
                g.tick(16); g.push16(0x077F); g.pc = 0x6042; return;
            }
            0x077F => {
                g.tick(16); g.push16(0x0782); g.pc = 0x2176; return;
            }
            0x0782 => {
                g.tick(16);
                g.pc = 0x5CE4;
                return;
            }
            0x0785 => {
                g.tick(12); g.write8(0xCFC6, g.a);
                g.tick(16); g.push16(0x078B); g.pc = 0x2233; return;
            }
            0x078B => {
                g.tick(12); g.a = g.read8(0xCFC6);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x078B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0791;
                if g.should_yield() { return; }
                continue;
            }
            0x0791 => {
                g.tick(16);
                g.pc = 0x1DD0;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_0794(g: &mut Gb) {
    loop {
        match g.pc {
            0x0794 => {
                g.tick(16); g.push16(0x0797); g.pc = 0x231C; return;
            }
            0x0797 => {
                g.tick(16); g.push16(0x079A); g.pc = 0x3DDB; return;
            }
            0x079A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCF0B, g.a);
                g.tick(12); g.write8(0xD056, g.a);
                g.tick(12); g.write8(0xD35C, g.a);
                g.tick(12); g.set_hl(0xD731);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x07AE); g.pc = 0x07BC; return;
            }
            0x07AE => {
                g.tick(16); g.push16(0x07B1); g.pc = 0x07C4; return;
            }
            0x07B1 => {
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x07B6); g.pc = 0x3E7E; return;
            }
            0x07B6 => {
                g.tick(16); g.push16(0x07B9); g.pc = 0x6042; return;
            }
            0x07B9 => {
                g.tick(16);
                g.pc = 0x5CE4;
                return;
            }
            0x07BC => {
                g.tick(8); g.b = 0x1C;
                g.tick(12); g.set_hl(0x4615);
                g.tick(16);
                g.pc = 0x3E84;
                return;
            }
            0x07C4 => {
                g.tick(12); g.a = g.read8(0xD6FF);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x07C9;
                if g.should_yield() { return; }
                continue;
            }
            0x07C9 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD6FF, g.a);
                g.tick(12); g.set_hl(0xD731);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(4, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x07D3;
                if g.should_yield() { return; }
                continue;
            }
            0x07D3 => {
                g.tick(16); g.push16(0x07D6); g.pc = 0x216B; return;
            }
            0x07D6 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x07D7 => {
                g.tick(12); g.a = g.read8(0xD6FF);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x07E4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x07DD;
                if g.should_yield() { return; }
                continue;
            }
            0x07DD => {
                g.tick(8); g.a = g.read8(0xFFD7);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x07F3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x07E2;
                if g.should_yield() { return; }
                continue;
            }
            0x07E2 => {
                g.tick(12);
                g.pc = 0x07E9;
                if g.should_yield() { return; }
                continue;
            }
            0x07E4 => {
                g.tick(16); g.push16(0x07E7); g.pc = 0x0805; return;
            }
            0x07E7 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x07F3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x07E9;
                if g.should_yield() { return; }
                continue;
            }
            0x07E9 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD6FF, g.a);
                g.tick(12); g.write8(0xD119, g.a);
                g.tick(16);
                g.pc = 0x0D5E;
                return;
            }
            0x07F3 => {
                g.tick(12); g.a = g.read8(0xD6FF);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x0D5E;
                    return;
                }
                g.tick(12);
                g.pc = 0x07FA;
                if g.should_yield() { return; }
                continue;
            }
            0x07FA => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x0D8A;
                    return;
                }
                g.tick(12);
                g.pc = 0x07FE;
                if g.should_yield() { return; }
                continue;
            }
            0x07FE => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x0D69;
                    return;
                }
                g.tick(12);
                g.pc = 0x0802;
                if g.should_yield() { return; }
                continue;
            }
            0x0800 => {
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.pc = 0x0802;
                if g.should_yield() { return; }
            }
            0x0802 => {
                g.tick(16);
                g.pc = 0x0D5E;
                return;
            }
            0x0805 => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.pc = 0x0808;
                if g.should_yield() { return; }
            }
            0x0808 => {
                g.tick(8); g.alu_cp(0x22);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0820;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x080C;
                if g.should_yield() { return; }
                continue;
            }
            0x080C => {
                g.tick(8); g.alu_cp(0x09);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0820;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0810;
                if g.should_yield() { return; }
                continue;
            }
            0x0810 => {
                g.tick(12); g.a = g.read8(0xD366);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.set_hl(0x0822);
                g.pc = 0x0817;
                if g.should_yield() { return; }
            }
            0x0817 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0820;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x081B;
                if g.should_yield() { return; }
                continue;
            }
            0x081B => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0817;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x081E;
                if g.should_yield() { return; }
                continue;
            }
            0x081E => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0820 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0828 => {
                g.tick(12); g.a = g.read8(0xD52D);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD52E);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(12); g.set_de(0x9000);
                g.tick(12); g.set_bc(0x0600);
                g.tick(12); g.a = g.read8(0xD52A);
                g.tick(16);
                g.pc = 0x009D;
                return;
            }
            0x083C => {
                g.tick(12); g.set_hl(0xC6E8);
                g.tick(12); g.set_bc(0x0514);
                g.tick(12); g.a = g.read8(0xD3AC);
                g.tick(16); g.push16(0x0848); g.pc = 0x166E; return;
            }
            0x0848 => {
                g.tick(12); g.set_hl(0xC6E8);
                g.tick(12); g.a = g.read8(0xD368);
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(8); g.alu_add(0x06);
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.c = 0x03;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.a = g.read8(0xD369);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xD36A);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xD367);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x0869;
                if g.should_yield() { return; }
            }
            0x0869 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x086D;
                if g.should_yield() { return; }
            }
            0x086D => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x086D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0873;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_0873(g: &mut Gb) {
    loop {
        match g.pc {
            0x0873 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.a = g.read8(0xFF8B);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x087B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x087A;
                if g.should_yield() { return; }
                continue;
            }
            0x087A => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.pc = 0x087B;
                if g.should_yield() { return; }
            }
            0x087B => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0869;
                    return;
                }
                g.tick(8);
                g.pc = 0x087E;
                if g.should_yield() { return; }
                continue;
            }
            0x087E => {
                g.tick(12); g.a = g.read8(0xD370);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x08A5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0885;
                if g.should_yield() { return; }
                continue;
            }
            0x0885 => {
                g.tick(16); g.push16(0x0888); g.pc = 0x0F8B; return;
            }
            0x0888 => {
                g.tick(12); g.a = g.read8(0xD371);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD372);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(12); g.a = g.read8(0xD373);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xD374);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xD375);
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(12); g.a = g.read8(0xD376);
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x08A5); g.pc = 0x0919; return;
            }
            0x08A5 => {
                g.tick(12); g.a = g.read8(0xD37B);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x08CC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x08AC;
                if g.should_yield() { return; }
                continue;
            }
            0x08AC => {
                g.tick(16); g.push16(0x08AF); g.pc = 0x0F8B; return;
            }
            0x08AF => {
                g.tick(12); g.a = g.read8(0xD37C);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD37D);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(12); g.a = g.read8(0xD37E);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xD37F);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xD380);
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(12); g.a = g.read8(0xD381);
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x08CC); g.pc = 0x0919; return;
            }
            0x08CC => {
                g.tick(12); g.a = g.read8(0xD386);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x08F2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x08D3;
                if g.should_yield() { return; }
                continue;
            }
            0x08D3 => {
                g.tick(16); g.push16(0x08D6); g.pc = 0x0F8B; return;
            }
            0x08D6 => {
                g.tick(12); g.a = g.read8(0xD387);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD388);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(12); g.a = g.read8(0xD389);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xD38A);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xD38B);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD38C);
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(16); g.push16(0x08F2); g.pc = 0x093D; return;
            }
            0x08F2 => {
                g.tick(12); g.a = g.read8(0xD391);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0918;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x08F9;
                if g.should_yield() { return; }
                continue;
            }
            0x08F9 => {
                g.tick(16); g.push16(0x08FC); g.pc = 0x0F8B; return;
            }
            0x08FC => {
                g.tick(12); g.a = g.read8(0xD392);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD393);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(12); g.a = g.read8(0xD394);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xD395);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xD396);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD397);
                g.tick(8); g.write8(0xFF8B, g.a);
                g.tick(16); g.push16(0x0918); g.pc = 0x093D; return;
            }
            0x0918 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0919 => {
                g.tick(8); g.c = 0x03;
                g.pc = 0x091B;
                if g.should_yield() { return; }
            }
            0x091B => {
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = g.read8(0xFF8B);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.pc = 0x0920;
                if g.should_yield() { return; }
            }
            0x0920 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0920;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0926;
                if g.should_yield() { return; }
                continue;
            }
            0x0926 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x092F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x092E;
                if g.should_yield() { return; }
                continue;
            }
            0x092E => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.pc = 0x092F;
                if g.should_yield() { return; }
            }
            0x092F => {
                g.tick(12); g.a = g.read8(0xD368);
                g.tick(8); g.alu_add(0x06);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x0939;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0938;
                if g.should_yield() { return; }
                continue;
            }
            0x0938 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x0939;
                if g.should_yield() { return; }
            }
            0x0939 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x091B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x093C;
                if g.should_yield() { return; }
                continue;
            }
            0x093C => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x093D => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.c = 0x03;
                g.pc = 0x0941;
                if g.should_yield() { return; }
            }
            0x0941 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0941;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0947;
                if g.should_yield() { return; }
                continue;
            }
            0x0947 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.a = g.read8(0xFF8B);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x0950;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x094F;
                if g.should_yield() { return; }
                continue;
            }
            0x094F => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.pc = 0x0950;
                if g.should_yield() { return; }
            }
            0x0950 => {
                g.tick(12); g.a = g.read8(0xD368);
                g.tick(8); g.alu_add(0x06);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x095A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0959;
                if g.should_yield() { return; }
                continue;
            }
            0x0959 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x095A;
                if g.should_yield() { return; }
            }
            0x095A => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x093D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x095D;
                if g.should_yield() { return; }
                continue;
            }
            0x095D => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x095E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(12); g.a = g.read8(0xD4AF);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0970;
                    return;
                }
                g.tick(8);
                g.pc = 0x0967;
                if g.should_yield() { return; }
                continue;
            }
            0x0967 => {
                g.tick(8); g.a = 0x35;
                g.tick(16); g.push16(0x096C); g.pc = 0x3EB4; return;
            }
            0x096C => {
                g.tick(16); g.push16(0x096F); g.pc = 0x09F2; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_096f(g: &mut Gb) {
    loop {
        match g.pc {
            0x096F => {
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x0970;
                if g.should_yield() { return; }
                continue;
            }
            0x0970 => {
                g.tick(8); g.a = 0x35;
                g.tick(16); g.push16(0x0975); g.pc = 0x3EB4; return;
            }
            0x0975 => {
                g.tick(12); g.set_hl(0xD531);
                g.tick(8); g.b = 0x03;
                g.tick(8); g.d = 0x20;
                g.pc = 0x097C;
                if g.should_yield() { return; }
            }
            0x097C => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0985;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0980;
                if g.should_yield() { return; }
                continue;
            }
            0x0980 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x097C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0983;
                if g.should_yield() { return; }
                continue;
            }
            0x0983 => {
                g.tick(8); g.d = 0x10;
                g.pc = 0x0985;
                if g.should_yield() { return; }
            }
            0x0985 => {
                g.tick(12); g.set_bc(0x3C40);
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0996;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x098F;
                if g.should_yield() { return; }
                continue;
            }
            0x098F => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = 0x08;
                g.tick(12);
                g.pc = 0x09B1;
                if g.should_yield() { return; }
                continue;
            }
            0x0996 => {
                g.tick(8); g.alu_cp(0x00);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x09A1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x099A;
                if g.should_yield() { return; }
                continue;
            }
            0x099A => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = 0x04;
                g.tick(12);
                g.pc = 0x09B1;
                if g.should_yield() { return; }
                continue;
            }
            0x09A1 => {
                g.tick(8); g.alu_cp(0x0C);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x09AC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x09A5;
                if g.should_yield() { return; }
                continue;
            }
            0x09A5 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.a = 0x01;
                g.tick(12);
                g.pc = 0x09B1;
                if g.should_yield() { return; }
                continue;
            }
            0x09AC => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.a = 0x02;
                g.pc = 0x09B1;
                if g.should_yield() { return; }
            }
            0x09B1 => {
                g.tick(12); g.write8(0xD529, g.a);
                g.tick(12); g.set_hl(0xC110);
                g.tick(8); g.e = 0x01;
                g.tick(8); g.d = 0x0F;
                g.pc = 0x09BB;
                if g.should_yield() { return; }
            }
            0x09BB => {
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x09CF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x09C0;
                if g.should_yield() { return; }
                continue;
            }
            0x09C0 => {
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x09CF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x09C5;
                if g.should_yield() { return; }
                continue;
            }
            0x09C5 => {
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x09CF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x09CA;
                if g.should_yield() { return; }
                continue;
            }
            0x09CA => {
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x09DA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x09CF;
                if g.should_yield() { return; }
                continue;
            }
            0x09CF => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(8); g.alu_add(0x10);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x09BB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x09D8;
                if g.should_yield() { return; }
                continue;
            }
            0x09D8 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x09DA => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(8); g.alu_and(0xF0);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(8); g.alu_cp(0x0F);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x09F0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x09EB;
                if g.should_yield() { return; }
                continue;
            }
            0x09EB => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xD435, g.a);
                g.pc = 0x09F0;
                if g.should_yield() { return; }
            }
            0x09F0 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x09F2 => {
                g.tick(12); g.set_hl(0xD4B0);
                g.tick(12); g.a = g.read8(0xD4AF);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.c = 0x00;
                g.pc = 0x09FB;
                if g.should_yield() { return; }
            }
            0x09FB => {
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0A03;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0A00;
                if g.should_yield() { return; }
                continue;
            }
            0x0A00 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x0A17;
                if g.should_yield() { return; }
                continue;
            }
            0x0A03 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.e; g.alu_cp(v_t);
                g.pc = 0x0A05;
                if g.should_yield() { return; }
            }
            0x0A05 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0A17;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0A07;
                if g.should_yield() { return; }
                continue;
            }
            0x0A06 => {
                g.tick(4); g.do_stop(); g.pc = 0x0A08; return;
            }
            0x0A07 => {
                g.tick(8); g.push16(g.hl());
                g.pc = 0x0A08;
                if g.should_yield() { return; }
            }
            0x0A08 => {
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0xD4D0);
                g.pc = 0x0A0C;
                if g.should_yield() { return; }
            }
            0x0A0A => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x0A0B;
                if g.should_yield() { return; }
                continue;
            }
            0x0A0B => {
                if !g.flag_c() {
                    g.tick(16); g.push16(0x0A0E); g.pc = 0x0006; return;
                }
                g.tick(12);
                g.pc = 0x0A0E;
                if g.should_yield() { return; }
                continue;
            }
            0x0A0C => {
                g.tick(8); g.b = 0x00;
                g.pc = 0x0A0E;
                if g.should_yield() { return; }
            }
            0x0A0E => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0A17 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x09FB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0A1A;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_0a1a(g: &mut Gb) {
    loop {
        match g.pc {
            0x0A1A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0A1C => {
                g.tick(12); g.a = g.read8(0xD735);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0A77;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0A23;
                if g.should_yield() { return; }
                continue;
            }
            0x0A23 => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0A77;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0A29;
                if g.should_yield() { return; }
                continue;
            }
            0x0A29 => {
                g.tick(12); g.a = g.read8(0xD529);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xC10C);
                g.tick(4); let v_t = g.d; g.alu_and(v_t);
                g.tick(4);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0A69;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0A34;
                if g.should_yield() { return; }
                continue;
            }
            0x0A34 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x0A3A); g.pc = 0x0983; return;
            }
            0x0A3A => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x0A5C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0A3C;
                if g.should_yield() { return; }
                continue;
            }
            0x0A3C => {
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(8); g.a = g.read8(0xFF8C);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0A5C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0A43;
                if g.should_yield() { return; }
                continue;
            }
            0x0A43 => {
                g.tick(8); g.alu_cp(0x0F);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0A69;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0A47;
                if g.should_yield() { return; }
                continue;
            }
            0x0A47 => {
                g.tick(16); g.push16(0x0A4A); g.pc = 0x154A; return;
            }
            0x0A4A => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0A69;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0A4C;
                if g.should_yield() { return; }
                continue;
            }
            0x0A4C => {
                g.tick(8); g.a = g.read8(0xFFB4);
                g.tick(8); g.alu_and(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0A5C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0A52;
                if g.should_yield() { return; }
                continue;
            }
            0x0A52 => {
                g.tick(12); g.set_hl(0xD434);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0A5C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0A59;
                if g.should_yield() { return; }
                continue;
            }
            0x0A59 => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0A69;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0A5C;
                if g.should_yield() { return; }
                continue;
            }
            0x0A5C => {
                g.tick(12); g.set_hl(0x0ADA);
                g.tick(16); g.push16(0x0A62); g.pc = 0x0A86; return;
            }
            0x0A62 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x0A69;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0A64;
                if g.should_yield() { return; }
                continue;
            }
            0x0A64 => {
                g.tick(16); g.push16(0x0A67); g.pc = 0x0A79; return;
            }
            0x0A67 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x0A77;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0A69;
                if g.should_yield() { return; }
                continue;
            }
            0x0A69 => {
                g.tick(12); g.a = g.read8(0xC02A);
                g.tick(8); g.alu_cp(0xB4);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0A75;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0A70;
                if g.should_yield() { return; }
                continue;
            }
            0x0A70 => {
                g.tick(8); g.a = 0xB4;
                g.tick(16); g.push16(0x0A75); g.pc = 0x2238; return;
            }
            0x0A75 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0A77 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0A79 => {
                g.tick(8); g.a = 0x35;
                g.tick(16); g.push16(0x0A7E); g.pc = 0x3EB4; return;
            }
            0x0A7E => {
                g.tick(12); g.a = g.read8(0xCFC5);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(16); g.push16(0x0A85); g.pc = 0x15C3; return;
            }
            0x0A85 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0A86 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = 0x35;
                g.tick(16); g.push16(0x0A8C); g.pc = 0x3EB4; return;
            }
            0x0A8C => {
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.b = 0x06;
                g.tick(12); g.set_hl(0x67F4);
                g.tick(16); g.push16(0x0A96); g.pc = 0x3E84; return;
            }
            0x0A96 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(12); g.a = g.read8(0xD735);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x0AA0;
                if g.should_yield() { return; }
                continue;
            }
            0x0AA0 => {
                g.tick(12); g.a = g.read8(0xC45C);
                g.tick(12); g.write8(0xCF0E, g.a);
                g.pc = 0x0AA6;
                if g.should_yield() { return; }
            }
            0x0AA6 => {
                g.tick(12); g.a = g.read8(0xCFC5);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x0AAA;
                if g.should_yield() { return; }
            }
            0x0AAA => {
                g.tick(12); g.a = g.read8(0xD366);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0AD8;
                    return;
                }
                g.tick(8);
                g.pc = 0x0AB3;
                if g.should_yield() { return; }
                continue;
            }
            0x0AB3 => {
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0ABA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0AB6;
                if g.should_yield() { return; }
                continue;
            }
            0x0AB6 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.pc = 0x0AB7;
                if g.should_yield() { return; }
            }
            0x0AB7 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x0AAA;
                if g.should_yield() { return; }
                continue;
            }
            0x0ABA => {
                g.tick(12); g.a = g.read8(0xCF0E);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0AC9;
                    return;
                }
                g.tick(8);
                g.pc = 0x0AC2;
                if g.should_yield() { return; }
                continue;
            }
            0x0AC2 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0AD0;
                    return;
                }
                g.tick(8);
                g.pc = 0x0AC7;
                if g.should_yield() { return; }
                continue;
            }
            0x0AC7 => {
                g.tick(12);
                g.pc = 0x0AB7;
                if g.should_yield() { return; }
                continue;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_0ac9(g: &mut Gb) {
    loop {
        match g.pc {
            0x0AC9 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0AD6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0ACE;
                if g.should_yield() { return; }
                continue;
            }
            0x0ACE => {
                g.tick(12);
                g.pc = 0x0AAA;
                return;
            }
            0x0AD0 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.c; g.alu_cp(v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0AAA;
                    return;
                }
                g.tick(8);
                g.pc = 0x0AD6;
                if g.should_yield() { return; }
                continue;
            }
            0x0AD6 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0AD8 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0AFC => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(8); g.l = 0x03;
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(8); g.l = 0x11;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(8); g.push16(0x0B06); g.pc = 0x0038; return;
            }
            0x0B06 => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xD52A);
                g.tick(16); g.push16(0x0B0F); g.pc = 0x3E7E; return;
            }
            0x0B0F => {
                g.tick(12); g.a = g.read8(0xD35E);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xD35F);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.set_hl(0xC508);
                g.tick(8); g.b = 0x05;
                g.pc = 0x0B1C;
                if g.should_yield() { return; }
            }
            0x0B1C => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.c = 0x06;
                g.pc = 0x0B20;
                if g.should_yield() { return; }
            }
            0x0B20 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(16); g.push16(0x0B28); g.pc = 0x0C21; return;
            }
            0x0B28 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0B20;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0B33;
                if g.should_yield() { return; }
                continue;
            }
            0x0B33 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(12); g.a = g.read8(0xD368);
                g.tick(8); g.alu_add(0x06);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x0B3E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0B3D;
                if g.should_yield() { return; }
                continue;
            }
            0x0B3D => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x0B3E;
                if g.should_yield() { return; }
            }
            0x0B3E => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.a = 0x60;
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x0B46;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0B45;
                if g.should_yield() { return; }
                continue;
            }
            0x0B45 => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.pc = 0x0B46;
                if g.should_yield() { return; }
            }
            0x0B46 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0B1C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0B49;
                if g.should_yield() { return; }
                continue;
            }
            0x0B49 => {
                g.tick(12); g.set_hl(0xC508);
                g.tick(12); g.set_bc(0x0000);
                g.tick(12); g.a = g.read8(0xD362);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0B59;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0B55;
                if g.should_yield() { return; }
                continue;
            }
            0x0B55 => {
                g.tick(12); g.set_bc(0x0030);
                g.tick(8); g.alu_add_hl(g.bc());
                g.pc = 0x0B59;
                if g.should_yield() { return; }
            }
            0x0B59 => {
                g.tick(12); g.a = g.read8(0xD363);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0B63;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0B5F;
                if g.should_yield() { return; }
                continue;
            }
            0x0B5F => {
                g.tick(12); g.set_bc(0x0002);
                g.tick(8); g.alu_add_hl(g.bc());
                g.pc = 0x0B63;
                if g.should_yield() { return; }
            }
            0x0B63 => {
                g.tick(12); g.set_de(0xC3A0);
                g.tick(8); g.b = 0x12;
                g.pc = 0x0B68;
                if g.should_yield() { return; }
            }
            0x0B68 => {
                g.tick(8); g.c = 0x14;
                g.pc = 0x0B6A;
                if g.should_yield() { return; }
            }
            0x0B6A => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0B6A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0B70;
                if g.should_yield() { return; }
                continue;
            }
            0x0B70 => {
                g.tick(8); g.a = 0x04;
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x0B77;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0B76;
                if g.should_yield() { return; }
                continue;
            }
            0x0B76 => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.pc = 0x0B77;
                if g.should_yield() { return; }
            }
            0x0B77 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0B68;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0B7A;
                if g.should_yield() { return; }
                continue;
            }
            0x0B7A => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x0B7E); g.pc = 0x3E7E; return;
            }
            0x0B7E => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0B7F => {
                g.tick(12); g.a = g.read8(0xCFCA);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(12); g.set_hl(0x410C);
                g.tick(8); g.b = 0x3C;
                g.tick(16); g.push16(0x0B90); g.pc = 0x3E84; return;
            }
            0x0B90 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0B95 => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(16); g.push16(0x0B9B); g.pc = 0x0BAA; return;
            }
            0x0B9B => {
                g.tick(12); g.a = g.read8(0xD525);
                g.tick(8); g.write8(0xFFD1, g.a);
                g.tick(12); g.a = g.read8(0xD526);
                g.tick(8); g.write8(0xFFD2, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFFD0, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0BAA => {
                g.tick(12); g.set_de(0xCBFC);
                g.tick(8); g.c = 0x28;
                g.pc = 0x0BAF;
                if g.should_yield() { return; }
            }
            0x0BAF => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0BAF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0BB5;
                if g.should_yield() { return; }
                continue;
            }
            0x0BB5 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0BB6 => {
                g.tick(12); g.set_hl(0xC4E0);
                g.tick(16); g.push16(0x0BBC); g.pc = 0x0BAA; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_0bbc(g: &mut Gb) {
    loop {
        match g.pc {
            0x0BBC => {
                g.tick(12); g.a = g.read8(0xD525);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD526);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(12); g.set_bc(0x0200);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(8); g.alu_and(0x03);
                g.tick(8); g.alu_or(0x98);
                g.tick(8); g.write8(0xFFD2, g.a);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(8); g.write8(0xFFD1, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(8); g.write8(0xFFD0, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0BD7 => {
                g.tick(12); g.set_hl(0xC3B2);
                g.tick(16); g.push16(0x0BDD); g.pc = 0x0BF6; return;
            }
            0x0BDD => {
                g.tick(12); g.a = g.read8(0xD525);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_and(0xE0);
                g.pc = 0x0BE3;
                if g.should_yield() { return; }
            }
            0x0BE3 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_add(0x12);
                g.tick(8); g.alu_and(0x1F);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(8); g.write8(0xFFD1, g.a);
                g.tick(12); g.a = g.read8(0xD526);
                g.tick(8); g.write8(0xFFD2, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFD0, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0BF6 => {
                g.tick(12); g.set_de(0xCBFC);
                g.tick(8); g.c = 0x12;
                g.pc = 0x0BFB;
                if g.should_yield() { return; }
            }
            0x0BFB => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.a = 0x13;
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x0C08;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0C07;
                if g.should_yield() { return; }
                continue;
            }
            0x0C07 => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.pc = 0x0C08;
                if g.should_yield() { return; }
            }
            0x0C08 => {
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0BFB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0C0B;
                if g.should_yield() { return; }
                continue;
            }
            0x0C0B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0C0C => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(16); g.push16(0x0C12); g.pc = 0x0BF6; return;
            }
            0x0C12 => {
                g.tick(12); g.a = g.read8(0xD525);
                g.tick(8); g.write8(0xFFD1, g.a);
                g.tick(12); g.a = g.read8(0xD526);
                g.tick(8); g.write8(0xFFD2, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFD0, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0C21 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xD52B);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD52C);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.alu_and(0xF0);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.c = 0x04;
                g.pc = 0x0C3B;
                if g.should_yield() { return; }
            }
            0x0C3B => {
                g.tick(8); g.push16(g.bc());
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.set_bc(0x0015);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0C3B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0C50;
                if g.should_yield() { return; }
                continue;
            }
            0x0C50 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0C51 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC103, g.a);
                g.tick(12); g.write8(0xC105, g.a);
                g.tick(16); g.push16(0x0C5B); g.pc = 0x0D2C; return;
            }
            0x0C5B => {
                g.tick(16); g.push16(0x0C5E); g.pc = 0x01B9; return;
            }
            0x0C5E => {
                g.tick(16); g.push16(0x0C61); g.pc = 0x0C65; return;
            }
            0x0C61 => {
                g.tick(16); g.push16(0x0C64); g.pc = 0x0C7B; return;
            }
            0x0C64 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0C65 => {
                g.tick(12); g.a = g.read8(0xD732);
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x0C6B;
                if g.should_yield() { return; }
                continue;
            }
            0x0C6B => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0x1C);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x0C71;
                if g.should_yield() { return; }
                continue;
            }
            0x0C71 => {
                g.tick(8); g.a = g.read8(0xFFB4);
                g.tick(8); g.alu_and(0xF3);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x0C76;
                if g.should_yield() { return; }
                continue;
            }
            0x0C76 => {
                g.tick(8); g.a = 0x80;
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0C7B => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x0C81;
                if g.should_yield() { return; }
                continue;
            }
            0x0C81 => {
                g.tick(8); g.a = g.read8(0xFFB4);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCD3B);
                g.tick(4); let v_t = g.b; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x0C89;
                if g.should_yield() { return; }
                continue;
            }
            0x0C89 => {
                g.tick(16); g.push16(0x0C8C); g.pc = 0x0CB3; return;
            }
            0x0C8C => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x0C97;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0C8E;
                if g.should_yield() { return; }
                continue;
            }
            0x0C8E => {
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x0C92;
                if g.should_yield() { return; }
                continue;
            }
            0x0C92 => {
                g.tick(8); g.write8(0xFFB3, g.a);
                g.tick(8); g.write8(0xFFB2, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0C97 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCD3A, g.a);
                g.tick(12); g.write8(0xCD38, g.a);
                g.tick(12); g.write8(0xCCD3, g.a);
                g.tick(12); g.write8(0xCD6B, g.a);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(12); g.set_hl(0xD735);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0xF8);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0CB3 => {
                g.tick(12); g.set_hl(0xCD38);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0CC8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0CBC;
                if g.should_yield() { return; }
                continue;
            }
            0x0CBC => {
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0xCCD3);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0CC8 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0CCA => {
                g.tick(12); g.a = g.read8(0xD72F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x0D2A;
                    return;
                }
                g.tick(12);
                g.pc = 0x0CD2;
                if g.should_yield() { return; }
                continue;
            }
            0x0CD2 => {
                g.tick(12); g.a = g.read8(0xD529);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xC10C);
                g.tick(4); let v_t = g.d; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0CFC;
                    return;
                }
                g.tick(8);
                g.pc = 0x0CDC;
                if g.should_yield() { return; }
                continue;
            }
            0x0CDC => {
                g.tick(12); g.set_hl(0x0AFC);
                g.tick(16); g.push16(0x0CE2); g.pc = 0x0A86; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_0ce2(g: &mut Gb) {
    loop {
        match g.pc {
            0x0CE2 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x0CFC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0CE4;
                if g.should_yield() { return; }
                continue;
            }
            0x0CE4 => {
                g.tick(8); g.a = 0x35;
                g.tick(16); g.push16(0x0CE9); g.pc = 0x3EB4; return;
            }
            0x0CE9 => {
                g.tick(12); g.set_hl(0x6808);
                g.tick(8); g.b = 0x03;
                g.tick(16); g.push16(0x0CF1); g.pc = 0x3E84; return;
            }
            0x0CF1 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x0D2A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0CF3;
                if g.should_yield() { return; }
                continue;
            }
            0x0CF3 => {
                g.tick(12); g.a = g.read8(0xCFC5);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(16); g.push16(0x0CFA); g.pc = 0x15C3; return;
            }
            0x0CFA => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x0D14;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0CFC;
                if g.should_yield() { return; }
                continue;
            }
            0x0CFC => {
                g.tick(12); g.a = g.read8(0xC02A);
                g.tick(8); g.alu_cp(0xB4);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0D08;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0D03;
                if g.should_yield() { return; }
                continue;
            }
            0x0D03 => {
                g.tick(8); g.a = 0xB4;
                g.tick(16); g.push16(0x0D08); g.pc = 0x2238; return;
            }
            0x0D08 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(12);
                g.pc = 0x0D2B;
                if g.should_yield() { return; }
                continue;
            }
            0x0D14 => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD430, g.a);
                g.tick(12); g.set_hl(0xD42F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD6FF, g.a);
                g.tick(16); g.push16(0x0D25); g.pc = 0x07D7; return;
            }
            0x0D25 => {
                g.tick(16); g.push16(0x0D28); g.pc = 0x216B; return;
            }
            0x0D28 => {
                g.tick(12);
                g.pc = 0x0D2A;
                if g.should_yield() { return; }
                continue;
            }
            0x0D2A => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.pc = 0x0D2B;
                if g.should_yield() { return; }
            }
            0x0D2B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0D2C => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.b = 0x03;
                g.tick(12); g.set_hl(0x70A1);
                g.tick(16); g.push16(0x0D37); g.pc = 0x3E84; return;
            }
            0x0D37 => {
                g.tick(12); g.a = g.read8(0xCD60);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0D46;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0D3E;
                if g.should_yield() { return; }
                continue;
            }
            0x0D3E => {
                g.tick(8); g.b = 0x03;
                g.tick(12); g.set_hl(0x7131);
                g.tick(16); g.push16(0x0D46); g.pc = 0x3E84; return;
            }
            0x0D46 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16); g.push16(0x0D4C); g.pc = 0x30AE; return;
            }
            0x0D4C => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(16); g.push16(0x0D52); g.pc = 0x0F8B; return;
            }
            0x0D52 => {
                g.tick(12); g.set_hl(0xD36D);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.set_de(0x0D5D);
                g.tick(8); g.push16(g.de());
                g.tick(4); g.pc = g.hl(); return;
            }
            0x0D5D => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x0D5E => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD472, g.a);
                g.tick(8); g.b = 0x05;
                g.tick(12); g.set_de(0x4571);
                g.tick(12);
                g.pc = 0x0D8F;
                if g.should_yield() { return; }
                continue;
            }
            0x0D69 => {
                g.tick(12); g.a = g.read8(0xD472);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0D75;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0D6F;
                if g.should_yield() { return; }
                continue;
            }
            0x0D6F => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0D83;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0D72;
                if g.should_yield() { return; }
                continue;
            }
            0x0D72 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0D7C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0D75;
                if g.should_yield() { return; }
                continue;
            }
            0x0D75 => {
                g.tick(12); g.a = g.read8(0xD471);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x0D83;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0D7C;
                if g.should_yield() { return; }
                continue;
            }
            0x0D7C => {
                g.tick(8); g.b = 0x3F;
                g.tick(12); g.set_de(0x6DEF);
                g.tick(12);
                g.pc = 0x0D8F;
                if g.should_yield() { return; }
                continue;
            }
            0x0D83 => {
                g.tick(8); g.b = 0x05;
                g.tick(12); g.set_de(0x7AB1);
                g.tick(12);
                g.pc = 0x0D8F;
                if g.should_yield() { return; }
                continue;
            }
            0x0D8A => {
                g.tick(8); g.b = 0x05;
                g.tick(12); g.set_de(0x43F1);
                g.pc = 0x0D8F;
                if g.should_yield() { return; }
            }
            0x0D8F => {
                g.tick(12); g.set_hl(0x8000);
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.c = 0x0C;
                g.tick(16); g.push16(0x0D9A); g.pc = 0x15FE; return;
            }
            0x0D9A => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.a = 0xC0;
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x0DA4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x0DA3;
                if g.should_yield() { return; }
                continue;
            }
            0x0DA3 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x0DA4;
                if g.should_yield() { return; }
            }
            0x0DA4 => {
                g.tick(8);
                g.h = g.h | 0x08;
                g.tick(8); g.c = 0x0C;
                g.tick(16);
                g.pc = 0x15FE;
                return;
            }
            0x0DAB => {
                g.tick(8); g.b = 0x03;
                g.tick(12); g.set_hl(0x6F93);
                g.tick(16); g.push16(0x0DB3); g.pc = 0x3E84; return;
            }
            0x0DB3 => {
                g.tick(12);
                g.pc = 0x0DBD;
                if g.should_yield() { return; }
                continue;
            }
            0x0DBD => {
                g.tick(12); g.a = g.read8(0xD366);
                g.tick(12); g.write8(0xD118, g.a);
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(16); g.push16(0x0DC9); g.pc = 0x0F8B; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

