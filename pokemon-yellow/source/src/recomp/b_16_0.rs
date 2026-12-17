// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x16 (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_16_4d99(g: &mut Gb) {
    loop {
        match g.pc {
            0x4D99 => {
                g.tick(12); g.a = g.read8(0xCF97);
                g.tick(12); g.write8(0xD0B4, g.a);
                g.tick(16); g.push16(0x4DA2); g.pc = 0x132F; return;
            }
            0x4DA2 => {
                g.tick(8); g.d = 0x01;
                g.pc = 0x4DA4;
                if g.should_yield() { return; }
            }
            0x4DA4 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(16); g.push16(0x4DA8); g.pc = 0x4DC0; return;
            }
            0x4DA8 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xCFA7);
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.c; g.alu_sbc(v_t);
                g.tick(8); g.a = g.read8(0xFF96);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_sbc(v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4DA4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4DBE;
                if g.should_yield() { return; }
                continue;
            }
            0x4DBE => {
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4DC0 => {
                g.tick(12); g.a = g.read8(0xD0CA);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0x4E73);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(16); g.push16(0x4DCF); g.pc = 0x4E66; return;
            }
            0x4DCF => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(16); g.push16(0x4DD5); g.pc = 0x38A5; return;
            }
            0x4DD5 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0xF0);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(16); g.push16(0x4DDF); g.pc = 0x38A5; return;
            }
            0x4DDF => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_and(0x0F);
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(8); g.b = 0x04;
                g.tick(16); g.push16(0x4DE9); g.pc = 0x38B2; return;
            }
            0x4DE9 => {
                g.tick(8); g.a = g.read8(0xFF96);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x4DF5); g.pc = 0x4E66; return;
            }
            0x4DF5 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x7F);
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(16); g.push16(0x4DFD); g.pc = 0x38A5; return;
            }
            0x4DFD => {
                g.tick(8); g.a = g.read8(0xFF96);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.write8(0xFF98, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(16); g.push16(0x4E16); g.pc = 0x38A5; return;
            }
            0x4E16 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(8); g.write8(0xFF98, g.a);
                g.tick(8); g.b = 0x00;
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(8); g.a = g.read8(0xFF96);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.alu_and(0x80);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E41;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E2D;
                if g.should_yield() { return; }
                continue;
            }
            0x4E2D => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(8); g.write8(0xFF98, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.a = g.read8(0xFF96);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(12);
                g.pc = 0x4E53;
                if g.should_yield() { return; }
                continue;
            }
            0x4E41 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(8); g.write8(0xFF98, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.a = g.read8(0xFF96);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(8); g.write8(0xFF96, g.a);
                g.pc = 0x4E53;
                if g.should_yield() { return; }
            }
            0x4E53 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.a = g.read8(0xFF98);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(8); g.write8(0xFF98, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.a = g.read8(0xFF97);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.a = g.read8(0xFF96);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4E66 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF96, g.a);
                g.tick(8); g.write8(0xFF97, g.a);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.write8(0xFF98, g.a);
                g.tick(8); g.write8(0xFF99, g.a);
                g.tick(16);
                g.pc = 0x38A5;
                return;
            }
            0x4E8B => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4EA8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E90;
                if g.should_yield() { return; }
                continue;
            }
            0x4E90 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4EB1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E94;
                if g.should_yield() { return; }
                continue;
            }
            0x4E94 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4EBA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E98;
                if g.should_yield() { return; }
                continue;
            }
            0x4E98 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4EC3;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E9C;
                if g.should_yield() { return; }
                continue;
            }
            0x4E9C => {
                g.tick(8); g.alu_and(0x07);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4E9F;
                if g.should_yield() { return; }
                continue;
            }
            0x4E9F => {
                g.tick(8); g.a = 0x92;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x8B;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x8F);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4EA8 => {
                g.tick(8); g.a = 0x8F;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x92;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x8D);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4EB1 => {
                g.tick(8); g.a = 0x81;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x91;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x8D);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4EBA => {
                g.tick(8); g.a = 0x85;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x91;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x99);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4EC3 => {
                g.tick(8); g.a = 0x8F;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x80;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0x91);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4ECC => {
                g.tick(12); g.set_hl(0x4F28);
                g.tick(16); g.push16(0x4ED2); g.pc = 0x3C36; return;
            }
            0x4ED2 => {
                g.tick(16); g.push16(0x4ED5); g.pc = 0x35EF; return;
            }
            0x4ED5 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F1D;
                    return;
                }
                g.tick(8);
                g.pc = 0x4EDB;
                if g.should_yield() { return; }
                continue;
            }
            0x4EDB => {
                g.tick(12); g.set_hl(0xD2F6);
                g.tick(8); g.b = 0x13;
                g.tick(16); g.push16(0x4EE3); g.pc = 0x2A81; return;
            }
            0x4EE3 => {
                g.tick(12); g.a = g.read8(0xD11D);
                g.tick(8); g.write8(0xFFDD, g.a);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFFDB);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4EF0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4EEE;
                if g.should_yield() { return; }
                continue;
            }
            0x4EEE => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4F13;
                    return;
                }
                g.tick(8);
                g.pc = 0x4EF0;
                if g.should_yield() { return; }
                continue;
            }
            0x4EF0 => {
                g.tick(12); g.set_hl(0x4F37);
                g.tick(16); g.push16(0x4EF6); g.pc = 0x3C36; return;
            }
            0x4EF6 => {
                g.tick(8); g.a = g.read8(0xFFDC);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.c = 0x01;
                g.tick(16); g.push16(0x4EFE); g.pc = 0x3E3F; return;
            }
            0x4EFE => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4F0A;
                    return;
                }
                g.tick(8);
                g.pc = 0x4F00;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_16_4f00(g: &mut Gb) {
    loop {
        match g.pc {
            0x4F00 => {
                g.tick(12); g.set_hl(0x4F3C);
                g.tick(16); g.push16(0x4F06); g.pc = 0x3C36; return;
            }
            0x4F06 => {
                g.tick(8); g.a = 0x01;
                g.tick(12);
                g.pc = 0x4F25;
                if g.should_yield() { return; }
                continue;
            }
            0x4F0A => {
                g.tick(12); g.set_hl(0x4F42);
                g.tick(16); g.push16(0x4F10); g.pc = 0x3C36; return;
            }
            0x4F10 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12);
                g.pc = 0x4F25;
                if g.should_yield() { return; }
                continue;
            }
            0x4F13 => {
                g.tick(12); g.set_hl(0x4F2D);
                g.tick(16); g.push16(0x4F19); g.pc = 0x3C36; return;
            }
            0x4F19 => {
                g.tick(8); g.a = 0x80;
                g.tick(12);
                g.pc = 0x4F25;
                if g.should_yield() { return; }
                continue;
            }
            0x4F1D => {
                g.tick(12); g.set_hl(0x4F32);
                g.tick(16); g.push16(0x4F23); g.pc = 0x3C36; return;
            }
            0x4F23 => {
                g.tick(8); g.a = 0xFF;
                g.pc = 0x4F25;
                if g.should_yield() { return; }
            }
            0x4F25 => {
                g.tick(8); g.write8(0xFFDB, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F47 => {
                g.tick(16); g.push16(0x4F4A); g.pc = 0x3C29; return;
            }
            0x4F4A => {
                g.tick(12); g.set_hl(0x4F6E);
                g.tick(12); g.set_de(0x4F5A);
                g.tick(12); g.a = g.read8(0xD5FF);
                g.tick(16); g.push16(0x4F56); g.pc = 0x30FC; return;
            }
            0x4F56 => {
                g.tick(12); g.write8(0xD5FF, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4FB8 => {
                g.tick(12); g.set_hl(0x4F6E);
                g.tick(16); g.push16(0x4FBE); g.pc = 0x3168; return;
            }
            0x4FBE => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4FD1 => {
                g.tick(12); g.set_hl(0x4F7A);
                g.tick(16); g.push16(0x4FD7); g.pc = 0x3168; return;
            }
            0x4FD7 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x4FEA => {
                g.tick(12); g.set_hl(0x4F86);
                g.tick(16); g.push16(0x4FF0); g.pc = 0x3168; return;
            }
            0x4FF0 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5003 => {
                g.tick(12); g.set_hl(0x4F92);
                g.tick(16); g.push16(0x5009); g.pc = 0x3168; return;
            }
            0x5009 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x501C => {
                g.tick(12); g.set_hl(0x4F9E);
                g.tick(16); g.push16(0x5022); g.pc = 0x3168; return;
            }
            0x5022 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5035 => {
                g.tick(12); g.set_hl(0x4FAA);
                g.tick(16); g.push16(0x503B); g.pc = 0x3168; return;
            }
            0x503B => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5052 => {
                g.tick(16); g.push16(0x5055); g.pc = 0x3C29; return;
            }
            0x5055 => {
                g.tick(12); g.set_hl(0x507F);
                g.tick(12); g.set_de(0x5065);
                g.tick(12); g.a = g.read8(0xD600);
                g.tick(16); g.push16(0x5061); g.pc = 0x30FC; return;
            }
            0x5061 => {
                g.tick(12); g.write8(0xD600, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x50ED => {
                g.tick(12); g.set_hl(0x507F);
                g.tick(16); g.push16(0x50F3); g.pc = 0x3168; return;
            }
            0x50F3 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5106 => {
                g.tick(12); g.set_hl(0x508B);
                g.tick(16); g.push16(0x510C); g.pc = 0x3168; return;
            }
            0x510C => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x511F => {
                g.tick(12); g.set_hl(0x5097);
                g.tick(16); g.push16(0x5125); g.pc = 0x3168; return;
            }
            0x5125 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5138 => {
                g.tick(12); g.set_hl(0x50A3);
                g.tick(16); g.push16(0x513E); g.pc = 0x3168; return;
            }
            0x513E => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5151 => {
                g.tick(12); g.set_hl(0x50AF);
                g.tick(16); g.push16(0x5157); g.pc = 0x3168; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_16_5157(g: &mut Gb) {
    loop {
        match g.pc {
            0x5157 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x516A => {
                g.tick(12); g.set_hl(0x50BB);
                g.tick(16); g.push16(0x5170); g.pc = 0x3168; return;
            }
            0x5170 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5183 => {
                g.tick(12); g.set_hl(0x50C7);
                g.tick(16); g.push16(0x5189); g.pc = 0x3168; return;
            }
            0x5189 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x519C => {
                g.tick(12); g.set_hl(0x50D3);
                g.tick(16); g.push16(0x51A2); g.pc = 0x3168; return;
            }
            0x51A2 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x51B5 => {
                g.tick(12); g.set_hl(0x50DF);
                g.tick(16); g.push16(0x51BB); g.pc = 0x3168; return;
            }
            0x51BB => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x51D2 => {
                g.tick(16); g.push16(0x51D5); g.pc = 0x3C29; return;
            }
            0x51D5 => {
                g.tick(12); g.set_hl(0x51FF);
                g.tick(12); g.set_de(0x51E5);
                g.tick(12); g.a = g.read8(0xD604);
                g.tick(16); g.push16(0x51E1); g.pc = 0x30FC; return;
            }
            0x51E1 => {
                g.tick(12); g.write8(0xD604, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5249 => {
                g.tick(12); g.set_hl(0x51FF);
                g.tick(16); g.push16(0x524F); g.pc = 0x3168; return;
            }
            0x524F => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5262 => {
                g.tick(12); g.set_hl(0x520B);
                g.tick(16); g.push16(0x5268); g.pc = 0x3168; return;
            }
            0x5268 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x527B => {
                g.tick(12); g.set_hl(0x5217);
                g.tick(16); g.push16(0x5281); g.pc = 0x3168; return;
            }
            0x5281 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5294 => {
                g.tick(12); g.set_hl(0x5223);
                g.tick(16); g.push16(0x529A); g.pc = 0x3168; return;
            }
            0x529A => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x52AD => {
                g.tick(12); g.set_hl(0x522F);
                g.tick(16); g.push16(0x52B3); g.pc = 0x3168; return;
            }
            0x52B3 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x52C6 => {
                g.tick(12); g.set_hl(0x523B);
                g.tick(16); g.push16(0x52CC); g.pc = 0x3168; return;
            }
            0x52CC => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x52E8 => {
                g.tick(16); g.push16(0x52EB); g.pc = 0x3C29; return;
            }
            0x52EB => {
                g.tick(12); g.set_hl(0x5317);
                g.tick(12); g.set_de(0x52FB);
                g.tick(12); g.a = g.read8(0xD622);
                g.tick(16); g.push16(0x52F7); g.pc = 0x30FC; return;
            }
            0x52F7 => {
                g.tick(12); g.write8(0xD622, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5391 => {
                g.tick(12); g.set_hl(0x5317);
                g.tick(16); g.push16(0x5397); g.pc = 0x3168; return;
            }
            0x5397 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x53AA => {
                g.tick(12); g.set_hl(0x5323);
                g.tick(16); g.push16(0x53B0); g.pc = 0x3168; return;
            }
            0x53B0 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x53C3 => {
                g.tick(12); g.set_hl(0x532F);
                g.tick(16); g.push16(0x53C9); g.pc = 0x3168; return;
            }
            0x53C9 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x53DC => {
                g.tick(12); g.set_hl(0x533B);
                g.tick(16); g.push16(0x53E2); g.pc = 0x3168; return;
            }
            0x53E2 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x53F5 => {
                g.tick(12); g.set_hl(0x5347);
                g.tick(16); g.push16(0x53FB); g.pc = 0x3168; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_16_53fb(g: &mut Gb) {
    loop {
        match g.pc {
            0x53FB => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x540E => {
                g.tick(12); g.set_hl(0x5353);
                g.tick(16); g.push16(0x5414); g.pc = 0x3168; return;
            }
            0x5414 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5427 => {
                g.tick(12); g.set_hl(0x535F);
                g.tick(16); g.push16(0x542D); g.pc = 0x3168; return;
            }
            0x542D => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5440 => {
                g.tick(12); g.set_hl(0x536B);
                g.tick(16); g.push16(0x5446); g.pc = 0x3168; return;
            }
            0x5446 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5459 => {
                g.tick(12); g.set_hl(0x5377);
                g.tick(16); g.push16(0x545F); g.pc = 0x3168; return;
            }
            0x545F => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5472 => {
                g.tick(12); g.set_hl(0x5383);
                g.tick(16); g.push16(0x5478); g.pc = 0x3168; return;
            }
            0x5478 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x548F => {
                g.tick(16); g.push16(0x5492); g.pc = 0x3C29; return;
            }
            0x5492 => {
                g.tick(12); g.set_hl(0x552D);
                g.tick(12); g.set_de(0x54AD);
                g.tick(12); g.a = g.read8(0xD623);
                g.tick(16); g.push16(0x549E); g.pc = 0x30FC; return;
            }
            0x549E => {
                g.tick(12); g.write8(0xD623, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x54C6 => {
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x54CB); g.pc = 0x2817; return;
            }
            0x54CB => {
                g.tick(8); g.a = 0x84;
                g.tick(12); g.write8(0xD058, g.a);
                g.tick(8); g.a = 0x1E;
                g.tick(12); g.write8(0xD126, g.a);
                g.tick(8); g.a = 0x1E;
                g.tick(12); g.write8(0xCC4D, g.a);
                g.tick(8); g.a = 0x11;
                g.tick(16); g.push16(0x54DF); g.pc = 0x3EB4; return;
            }
            0x54DF => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xD623, g.a);
                g.tick(12); g.write8(0xDA38, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5592 => {
                g.tick(12); g.set_hl(0x552D);
                g.tick(16); g.push16(0x5598); g.pc = 0x3168; return;
            }
            0x5598 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x55AB => {
                g.tick(12); g.set_hl(0x5539);
                g.tick(16); g.push16(0x55B1); g.pc = 0x3168; return;
            }
            0x55B1 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x55C4 => {
                g.tick(12); g.set_hl(0x5545);
                g.tick(16); g.push16(0x55CA); g.pc = 0x3168; return;
            }
            0x55CA => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x55DD => {
                g.tick(12); g.set_hl(0x5551);
                g.tick(16); g.push16(0x55E3); g.pc = 0x3168; return;
            }
            0x55E3 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x55F6 => {
                g.tick(12); g.set_hl(0x555D);
                g.tick(16); g.push16(0x55FC); g.pc = 0x3168; return;
            }
            0x55FC => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x560F => {
                g.tick(12); g.set_hl(0x5569);
                g.tick(16); g.push16(0x5615); g.pc = 0x3168; return;
            }
            0x5615 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5628 => {
                g.tick(12); g.set_hl(0x5575);
                g.tick(16); g.push16(0x562E); g.pc = 0x3168; return;
            }
            0x562E => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x564A => {
                g.tick(16); g.push16(0x564D); g.pc = 0x3C29; return;
            }
            0x564D => {
                g.tick(12); g.set_hl(0x567B);
                g.tick(12); g.set_de(0x565D);
                g.tick(12); g.a = g.read8(0xD624);
                g.tick(16); g.push16(0x5659); g.pc = 0x30FC; return;
            }
            0x5659 => {
                g.tick(12); g.write8(0xD624, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x56F5 => {
                g.tick(12); g.set_hl(0x567B);
                g.tick(12);
                g.pc = 0x572E;
                return;
            }
            0x56FB => {
                g.tick(12); g.set_hl(0x5687);
                g.tick(12);
                g.pc = 0x572E;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_16_5701(g: &mut Gb) {
    loop {
        match g.pc {
            0x5701 => {
                g.tick(12); g.set_hl(0x5693);
                g.tick(12);
                g.pc = 0x572E;
                if g.should_yield() { return; }
                continue;
            }
            0x5707 => {
                g.tick(12); g.set_hl(0x569F);
                g.tick(12);
                g.pc = 0x572E;
                if g.should_yield() { return; }
                continue;
            }
            0x570D => {
                g.tick(12); g.set_hl(0x56AB);
                g.tick(12);
                g.pc = 0x572E;
                if g.should_yield() { return; }
                continue;
            }
            0x5713 => {
                g.tick(12); g.set_hl(0x56B7);
                g.tick(12);
                g.pc = 0x572E;
                if g.should_yield() { return; }
                continue;
            }
            0x5719 => {
                g.tick(12); g.set_hl(0x56C3);
                g.tick(12);
                g.pc = 0x572E;
                if g.should_yield() { return; }
                continue;
            }
            0x571F => {
                g.tick(12); g.set_hl(0x56CF);
                g.tick(12);
                g.pc = 0x572E;
                if g.should_yield() { return; }
                continue;
            }
            0x5725 => {
                g.tick(12); g.set_hl(0x56DB);
                g.tick(12);
                g.pc = 0x572E;
                if g.should_yield() { return; }
                continue;
            }
            0x572B => {
                g.tick(12); g.set_hl(0x56E7);
                g.pc = 0x572E;
                if g.should_yield() { return; }
            }
            0x572E => {
                g.tick(16); g.push16(0x5731); g.pc = 0x3168; return;
            }
            0x5731 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x57CF => {
                g.tick(16); g.push16(0x57D2); g.pc = 0x3C29; return;
            }
            0x57D2 => {
                g.tick(12); g.set_hl(0x586B);
                g.tick(12); g.set_de(0x57ED);
                g.tick(12); g.a = g.read8(0xD625);
                g.tick(16); g.push16(0x57DE); g.pc = 0x30FC; return;
            }
            0x57DE => {
                g.tick(12); g.write8(0xD625, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5864 => {
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.tick(12); g.set_bc(0xDE30);
                g.tick(8); g.push16(0x586F); g.pc = 0x0010; return;
            }
            0x586F => {
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                g.pc = 0x5870;
                if g.should_yield() { return; }
            }
            0x5870 => {
                g.tick(4); let v_t = g.b; g.e = v_t;
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5872;
                if g.should_yield() { return; }
                continue;
            }
            0x5872 => {
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(16);
                g.pc = 0xC358;
                return;
            }
            0x587C => {
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.b; g.e = v_t;
                if g.flag_c() {
                    g.tick(16); g.push16(0x5882); g.pc = 0xDC58; return;
                }
                g.tick(12);
                g.pc = 0x5882;
                if g.should_yield() { return; }
                continue;
            }
            0x5882 => {
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5864;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5886;
                if g.should_yield() { return; }
                continue;
            }
            0x5886 => {
                g.tick(8); g.push16(0x5887); g.pc = 0x0010; return;
            }
            0x5887 => {
                g.tick(8); g.a = g.read8(0xFF58);
                g.tick(12); g.a = g.read8(0xF558);
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5870;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5892;
                if g.should_yield() { return; }
                continue;
            }
            0x5892 => {
                g.tick(8); g.push16(0x5893); g.pc = 0x0010; return;
            }
            0x5893 => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.tick(8); g.c = 0x59;
                g.pc = 0x5899;
                if g.should_yield() { return; }
            }
            0x5899 => {
                g.tick(8); g.c = 0x59;
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x587C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x589E;
                if g.should_yield() { return; }
                continue;
            }
            0x589E => {
                g.tick(8); g.push16(0x589F); g.pc = 0x0010; return;
            }
            0x589F => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.tick(4); g.op_daa();
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.tick(4); g.op_daa();
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.tick(8); g.b = 0x40;
                g.tick(8); g.alu_sbc(0xD7);
                g.tick(8); g.sp = g.sp.wrapping_sub(1);
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.tick(4); let v_t = g.l; g.b = v_t;
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.tick(8); g.push16(0x58B4); g.pc = 0x0038; return;
            }
            0x58B4 => {
                g.tick(12); g.write8(0x6B21, (g.sp & 0xFF) as u8); g.write8(0x6B22, (g.sp >> 8) as u8);
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(16); g.push16(0x58BB); g.pc = 0x3168; return;
            }
            0x58B5 => {
                g.tick(12); g.set_hl(0x586B);
                g.tick(16); g.push16(0x58BB); g.pc = 0x3168; return;
            }
            0x58BB => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x58CE => {
                g.tick(12); g.set_hl(0x5877);
                g.tick(16); g.push16(0x58D4); g.pc = 0x3168; return;
            }
            0x58D4 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x58E7 => {
                g.tick(12); g.set_hl(0x5883);
                g.tick(16); g.push16(0x58ED); g.pc = 0x3168; return;
            }
            0x58ED => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5900 => {
                g.tick(12); g.set_hl(0x588F);
                g.tick(16); g.push16(0x5906); g.pc = 0x3168; return;
            }
            0x5906 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5919 => {
                g.tick(12); g.set_hl(0x589B);
                g.tick(16); g.push16(0x591F); g.pc = 0x3168; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_16_591f(g: &mut Gb) {
    loop {
        match g.pc {
            0x591F => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5932 => {
                g.tick(12); g.set_hl(0x58A7);
                g.tick(16); g.push16(0x5938); g.pc = 0x3168; return;
            }
            0x5938 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5963 => {
                g.tick(16); g.push16(0x5966); g.pc = 0x3C29; return;
            }
            0x5966 => {
                g.tick(12); g.set_hl(0x5986);
                g.tick(12); g.set_de(0x5976);
                g.tick(12); g.a = g.read8(0xD626);
                g.tick(16); g.push16(0x5972); g.pc = 0x30FC; return;
            }
            0x5972 => {
                g.tick(12); g.write8(0xD626, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x59AC => {
                g.tick(12); g.set_hl(0x5986);
                g.tick(16); g.push16(0x59B2); g.pc = 0x3168; return;
            }
            0x59B2 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x59C5 => {
                g.tick(12); g.set_hl(0x5992);
                g.tick(16); g.push16(0x59CB); g.pc = 0x3168; return;
            }
            0x59CB => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x59DE => {
                g.tick(12); g.set_hl(0x599E);
                g.tick(16); g.push16(0x59E4); g.pc = 0x3168; return;
            }
            0x59E4 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5A0C => {
                g.tick(16); g.push16(0x5A0F); g.pc = 0x3C29; return;
            }
            0x5A0F => {
                g.tick(12); g.set_hl(0x5A19);
                g.tick(12); g.a = g.read8(0xD5F9);
                g.tick(16); g.push16(0x5A18); g.pc = 0x3D93; return;
            }
            0x5A18 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A1D => {
                g.tick(12); g.set_hl(0xD492);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(16); g.push16(0x5A25); g.pc = 0x5A44; return;
                }
                g.tick(12);
                g.pc = 0x5A25;
                if g.should_yield() { return; }
                continue;
            }
            0x5A25 => {
                g.tick(12); g.set_hl(0xD492);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A2B => {
                g.tick(12); g.set_hl(0xD492);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(16); g.push16(0x5A33); g.pc = 0x5A39; return;
                }
                g.tick(12);
                g.pc = 0x5A33;
                if g.should_yield() { return; }
                continue;
            }
            0x5A33 => {
                g.tick(12); g.set_hl(0xD492);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A39 => {
                g.tick(16); g.push16(0x5A3C); g.pc = 0x3E6D; return;
            }
            0x5A3C => {
                g.tick(8); g.a = g.read8(0xFFD3);
                g.tick(8); g.alu_cp(0x19);
                if g.flag_c() {
                    g.tick(16); g.push16(0x5A43); g.pc = 0x5A44; return;
                }
                g.tick(12);
                g.pc = 0x5A43;
                if g.should_yield() { return; }
                continue;
            }
            0x5A43 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A44 => {
                g.tick(12); g.a = g.read8(0xD471);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5A4A;
                if g.should_yield() { return; }
                continue;
            }
            0x5A4A => {
                g.tick(12); g.set_hl(0x4E73);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x5A52); g.pc = 0x3E84; return;
            }
            0x5A52 => {
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5A53;
                if g.should_yield() { return; }
                continue;
            }
            0x5A53 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD5F9, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD527, g.a);
                g.tick(16); g.push16(0x5A5F); g.pc = 0x231C; return;
            }
            0x5A5F => {
                g.tick(16); g.push16(0x5A62); g.pc = 0x231C; return;
            }
            0x5A62 => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xCD50, g.a);
                g.tick(8); g.a = 0x0F;
                g.tick(12); g.write8(0xCD4F, g.a);
                g.tick(8); g.a = 0x4C;
                g.tick(16); g.push16(0x5A71); g.pc = 0x3EB4; return;
            }
            0x5A71 => {
                g.tick(12); g.set_hl(0x5A8C);
                g.tick(16); g.push16(0x5A77); g.pc = 0x159B; return;
            }
            0x5A77 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xC131, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC139, g.a);
                g.tick(12); g.set_hl(0x4F20);
                g.tick(8); g.b = 0x3F;
                g.tick(16); g.push16(0x5A88); g.pc = 0x3E84; return;
            }
            0x5A88 => {
                g.tick(16); g.push16(0x5A8B); g.pc = 0x153A; return;
            }
            0x5A8B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5AA0 => {
                g.tick(12); g.set_hl(0xD770);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(2, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5AAF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5AA7;
                if g.should_yield() { return; }
                continue;
            }
            0x5AA7 => {
                g.tick(12); g.set_hl(0x5AD2);
                g.tick(16); g.push16(0x5AAD); g.pc = 0x3C36; return;
            }
            0x5AAD => {
                g.tick(12);
                g.pc = 0x5AC5;
                return;
            }
            0x5AAF => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5ABD;
                    return;
                }
                g.tick(8);
                g.pc = 0x5AB3;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_16_5ab3(g: &mut Gb) {
    loop {
        match g.pc {
            0x5AB3 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x5AC8);
                g.tick(16); g.push16(0x5ABB); g.pc = 0x3C36; return;
            }
            0x5ABB => {
                g.tick(12);
                g.pc = 0x5AC5;
                if g.should_yield() { return; }
                continue;
            }
            0x5ABD => {
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x5ACD);
                g.tick(16); g.push16(0x5AC5); g.pc = 0x3C36; return;
            }
            0x5AC5 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5AD8 => {
                g.tick(12); g.set_hl(0xD770);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(2, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5AE7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5ADF;
                if g.should_yield() { return; }
                continue;
            }
            0x5ADF => {
                g.tick(12); g.set_hl(0x5B0A);
                g.tick(16); g.push16(0x5AE5); g.pc = 0x3C36; return;
            }
            0x5AE5 => {
                g.tick(12);
                g.pc = 0x5AFD;
                if g.should_yield() { return; }
                continue;
            }
            0x5AE7 => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5AF5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5AEB;
                if g.should_yield() { return; }
                continue;
            }
            0x5AEB => {
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x5B00);
                g.tick(16); g.push16(0x5AF3); g.pc = 0x3C36; return;
            }
            0x5AF3 => {
                g.tick(12);
                g.pc = 0x5AFD;
                if g.should_yield() { return; }
                continue;
            }
            0x5AF5 => {
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x5B05);
                g.tick(16); g.push16(0x5AFD); g.pc = 0x3C36; return;
            }
            0x5AFD => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5B10 => {
                g.tick(12); g.set_hl(0x5B21);
                g.tick(16); g.push16(0x5B16); g.pc = 0x3C36; return;
            }
            0x5B16 => {
                g.tick(8); g.a = 0x04;
                g.tick(16); g.push16(0x5B1B); g.pc = 0x118B; return;
            }
            0x5B1B => {
                g.tick(16); g.push16(0x5B1E); g.pc = 0x373E; return;
            }
            0x5B1E => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5B27 => {
                g.tick(12); g.set_hl(0x5B38);
                g.tick(16); g.push16(0x5B2D); g.pc = 0x3C36; return;
            }
            0x5B2D => {
                g.tick(8); g.a = 0x3A;
                g.tick(16); g.push16(0x5B32); g.pc = 0x118B; return;
            }
            0x5B32 => {
                g.tick(16); g.push16(0x5B35); g.pc = 0x373E; return;
            }
            0x5B35 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5B36 => {
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x1723;
                    return;
                }
                g.tick(12);
                g.pc = 0x5B39;
                if g.should_yield() { return; }
                continue;
            }
            0x5B39 => {
                g.tick(12); g.set_hl(0x2B53);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(12); g.write8(0x7021, (g.sp & 0xFF) as u8); g.write8(0x7022, (g.sp >> 8) as u8);
                g.tick(8); g.push16(0x5B41); g.pc = 0x0010; return;
            }
            0x5B3E => {
                g.tick(12); g.set_hl(0xD770);
                g.pc = 0x5B41;
                if g.should_yield() { return; }
            }
            0x5B41 => {
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(2, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B59;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B45;
                if g.should_yield() { return; }
                continue;
            }
            0x5B45 => {
                g.tick(12); g.set_hl(0x5C1F);
                g.tick(16); g.push16(0x5B4B); g.pc = 0x3C36; return;
            }
            0x5B4B => {
                g.tick(16); g.push16(0x5B4E); g.pc = 0x35EF; return;
            }
            0x5B4E => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5BA3;
                    return;
                }
                g.tick(8);
                g.pc = 0x5B54;
                if g.should_yield() { return; }
                continue;
            }
            0x5B54 => {
                g.tick(12); g.set_hl(0x5C24);
                g.tick(12);
                g.pc = 0x5B98;
                return;
            }
            0x5B59 => {
                g.tick(12); g.a = g.read8(0xD770);
                g.tick(8);
                let v_t = g.a; g.cb_bit(1, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B95;
                    return;
                }
                g.tick(8);
                g.pc = 0x5B60;
                if g.should_yield() { return; }
                continue;
            }
            0x5B60 => {
                g.tick(12); g.set_hl(0x5BFC);
                g.tick(16); g.push16(0x5B66); g.pc = 0x3C36; return;
            }
            0x5B66 => {
                g.tick(16); g.push16(0x5B69); g.pc = 0x35EF; return;
            }
            0x5B69 => {
                g.tick(12); g.a = g.read8(0xCC26);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B90;
                    return;
                }
                g.tick(8);
                g.pc = 0x5B6F;
                if g.should_yield() { return; }
                continue;
            }
            0x5B6F => {
                g.tick(12); g.set_hl(0x5C01);
                g.tick(16); g.push16(0x5B75); g.pc = 0x3C36; return;
            }
            0x5B75 => {
                g.tick(12); g.set_bc(0x2D01);
                g.tick(16); g.push16(0x5B7B); g.pc = 0x3E3F; return;
            }
            0x5B7B => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5B8B;
                    return;
                }
                g.tick(8);
                g.pc = 0x5B7D;
                if g.should_yield() { return; }
                continue;
            }
            0x5B7D => {
                g.tick(12); g.set_hl(0x5C06);
                g.tick(16); g.push16(0x5B83); g.pc = 0x3C36; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_16_5b83(g: &mut Gb) {
    loop {
        match g.pc {
            0x5B83 => {
                g.tick(12); g.set_hl(0xD770);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5B8B => {
                g.tick(12); g.set_hl(0x5C1A);
                g.tick(12);
                g.pc = 0x5B98;
                if g.should_yield() { return; }
                continue;
            }
            0x5B90 => {
                g.tick(12); g.set_hl(0x5C10);
                g.tick(12);
                g.pc = 0x5B98;
                if g.should_yield() { return; }
                continue;
            }
            0x5B95 => {
                g.tick(12); g.set_hl(0x5C15);
                g.pc = 0x5B98;
                if g.should_yield() { return; }
            }
            0x5B98 => {
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x5B9C); g.pc = 0x1E6F; return;
            }
            0x5B9C => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16); g.push16(0x5BA0); g.pc = 0x3C36; return;
            }
            0x5BA0 => {
                g.tick(16);
                g.pc = 0x23D2;
                return;
            }
            0x5BA3 => {
                g.tick(16); g.push16(0x5BA6); g.pc = 0x3DD8; return;
            }
            0x5BA6 => {
                g.tick(16); g.push16(0x5BA9); g.pc = 0x0B06; return;
            }
            0x5BA9 => {
                g.tick(16); g.push16(0x5BAC); g.pc = 0x36EC; return;
            }
            0x5BAC => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD07C, g.a);
                g.tick(16); g.push16(0x5BB9); g.pc = 0x11C8; return;
            }
            0x5BB9 => {
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x5BC7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x5BBC;
                if g.should_yield() { return; }
                continue;
            }
            0x5BBC => {
                g.tick(16); g.push16(0x5BBF); g.pc = 0x3DD8; return;
            }
            0x5BBF => {
                g.tick(16); g.push16(0x5BC2); g.pc = 0x3DC2; return;
            }
            0x5BC2 => {
                g.tick(12); g.set_hl(0x5C24);
                g.tick(12);
                g.pc = 0x5B98;
                if g.should_yield() { return; }
                continue;
            }
            0x5BC7 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x4E24);
                g.tick(8); g.b = 0x3A;
                g.tick(16); g.push16(0x5BD8); g.pc = 0x3E84; return;
            }
            0x5BD8 => {
                g.tick(12); g.set_hl(0xD72F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xBF; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5BE0); g.pc = 0x3DD8; return;
            }
            0x5BE0 => {
                g.tick(16); g.push16(0x5BE3); g.pc = 0x2F83; return;
            }
            0x5BE3 => {
                g.tick(16); g.push16(0x5BE6); g.pc = 0x3DC2; return;
            }
            0x5BE6 => {
                g.tick(16); g.push16(0x5BE9); g.pc = 0x36F8; return;
            }
            0x5BE9 => {
                g.tick(16); g.push16(0x5BEC); g.pc = 0x3DDB; return;
            }
            0x5BEC => {
                g.tick(16); g.push16(0x5BEF); g.pc = 0x3DE0; return;
            }
            0x5BEF => {
                g.tick(12); g.set_hl(0x5C2E);
                g.tick(8); g.a = g.read8(0xFFDB);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B98;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5BF7;
                if g.should_yield() { return; }
                continue;
            }
            0x5BF7 => {
                g.tick(12); g.set_hl(0x5C29);
                g.tick(12);
                g.pc = 0x5B98;
                if g.should_yield() { return; }
                continue;
            }
            0x5C8C => {
                g.tick(16); g.push16(0x5C8F); g.pc = 0x5CA2; return;
            }
            0x5C8F => {
                g.tick(16); g.push16(0x5C92); g.pc = 0x3C29; return;
            }
            0x5C92 => {
                g.tick(12); g.set_hl(0x5D2B);
                g.tick(12); g.set_de(0x5D1B);
                g.tick(12); g.a = g.read8(0xD642);
                g.tick(16); g.push16(0x5C9E); g.pc = 0x30FC; return;
            }
            0x5C9E => {
                g.tick(12); g.write8(0xD642, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5CA2 => {
                g.tick(12); g.set_hl(0xD125);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(5, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xDF; g.write8(g.hl(), v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5CAA;
                if g.should_yield() { return; }
                continue;
            }
            0x5CAA => {
                g.tick(12); g.set_hl(0x5CD9);
                g.tick(16); g.push16(0x5CB0); g.pc = 0x5CDE; return;
            }
            0x5CB0 => {
                g.tick(16); g.push16(0x5CB3); g.pc = 0x5D0A; return;
            }
            0x5CB3 => {
                g.tick(12); g.a = g.read8(0xD825);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5CC9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5CBA;
                if g.should_yield() { return; }
                continue;
            }
            0x5CBA => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x54;
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x0202);
                g.tick(8); g.a = 0x17;
                g.tick(16); g.push16(0x5CC8); g.pc = 0x3EB4; return;
            }
            0x5CC8 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.pc = 0x5CC9;
                if g.should_yield() { return; }
            }
            0x5CC9 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5CCC;
                if g.should_yield() { return; }
                continue;
            }
            0x5CCC => {
                g.tick(8); g.a = 0x54;
                g.tick(12); g.write8(0xD09E, g.a);
                g.tick(12); g.set_bc(0x0502);
                g.tick(8); g.a = 0x17;
                g.tick(16);
                g.pc = 0x3EB4;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

