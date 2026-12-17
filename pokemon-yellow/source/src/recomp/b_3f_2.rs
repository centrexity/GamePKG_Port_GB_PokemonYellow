// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x3F (part 2).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_3f_5514(g: &mut Gb) {
    loop {
        match g.pc {
            0x5514 => {
                g.tick(8); g.alu_xor(0x04);
                g.tick(12);
                g.pc = 0x558C;
                if g.should_yield() { return; }
                continue;
            }
            0x5518 => {
                g.tick(16); g.push16(0x551B); g.pc = 0x575F; return;
            }
            0x551B => {
                g.tick(12); g.set_hl(0x5523);
                g.tick(16); g.push16(0x5521); g.pc = 0x55A0; return;
            }
            0x5521 => {
                g.tick(12);
                g.pc = 0x558C;
                if g.should_yield() { return; }
                continue;
            }
            0x552C => {
                g.tick(16); g.push16(0x552F); g.pc = 0x575F; return;
            }
            0x552F => {
                g.tick(12); g.set_hl(0x5537);
                g.tick(16); g.push16(0x5535); g.pc = 0x55A0; return;
            }
            0x5535 => {
                g.tick(12);
                g.pc = 0x558C;
                if g.should_yield() { return; }
                continue;
            }
            0x5540 => {
                g.tick(16); g.push16(0x5543); g.pc = 0x575F; return;
            }
            0x5543 => {
                g.tick(12); g.set_hl(0x554B);
                g.tick(16); g.push16(0x5549); g.pc = 0x55A0; return;
            }
            0x5549 => {
                g.tick(12);
                g.pc = 0x558C;
                if g.should_yield() { return; }
                continue;
            }
            0x5553 => {
                g.tick(16); g.push16(0x5556); g.pc = 0x575F; return;
            }
            0x5556 => {
                g.tick(12); g.set_hl(0x555E);
                g.tick(16); g.push16(0x555C); g.pc = 0x55A0; return;
            }
            0x555C => {
                g.tick(12);
                g.pc = 0x558C;
                if g.should_yield() { return; }
                continue;
            }
            0x5566 => {
                g.tick(16); g.push16(0x5569); g.pc = 0x575F; return;
            }
            0x5569 => {
                g.tick(12); g.set_hl(0x5571);
                g.tick(16); g.push16(0x556F); g.pc = 0x55A0; return;
            }
            0x556F => {
                g.tick(12);
                g.pc = 0x558C;
                if g.should_yield() { return; }
                continue;
            }
            0x5579 => {
                g.tick(16); g.push16(0x557C); g.pc = 0x575F; return;
            }
            0x557C => {
                g.tick(12); g.set_hl(0x5584);
                g.tick(16); g.push16(0x5582); g.pc = 0x55A0; return;
            }
            0x5582 => {
                g.tick(12);
                g.pc = 0x558C;
                if g.should_yield() { return; }
                continue;
            }
            0x558C => {
                g.tick(4); g.op_rrca();
                g.tick(4); g.op_rrca();
                g.tick(8); g.alu_and(0x07);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(16); g.push16(0x5594); g.pc = 0x5784; return;
            }
            0x5594 => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(16); g.push16(0x5598); g.pc = 0x5601; return;
            }
            0x5598 => {
                g.tick(16); g.push16(0x559B); g.pc = 0x5775; return;
            }
            0x559B => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x559C;
                if g.should_yield() { return; }
                continue;
            }
            0x559C => {
                g.tick(16); g.push16(0x559F); g.pc = 0x54DC; return;
            }
            0x559F => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x55A0 => {
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.pc = 0x55A2;
                if g.should_yield() { return; }
            }
            0x55A2 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x55AD;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x55A6;
                if g.should_yield() { return; }
                continue;
            }
            0x55A6 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x55A2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x55AB;
                if g.should_yield() { return; }
                continue;
            }
            0x55AB => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x55AD => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x55B1 => {
                g.tick(8); g.a = 0x00;
                g.tick(12);
                g.pc = 0x55D1;
                return;
            }
            0x55B5 => {
                g.tick(8); g.a = 0x01;
                g.tick(12);
                g.pc = 0x55D1;
                return;
            }
            0x55B9 => {
                g.tick(8); g.a = 0x02;
                g.tick(12);
                g.pc = 0x55D1;
                return;
            }
            0x55BD => {
                g.tick(8); g.a = 0x03;
                g.tick(12);
                g.pc = 0x55D1;
                return;
            }
            0x55C1 => {
                g.tick(8); g.e = 0x04;
                g.tick(12);
                g.pc = 0x55D5;
                return;
            }
            0x55C5 => {
                g.tick(8); g.e = 0x05;
                g.tick(12);
                g.pc = 0x55D5;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3f_55c9(g: &mut Gb) {
    loop {
        match g.pc {
            0x55C9 => {
                g.tick(8); g.e = 0x06;
                g.tick(12);
                g.pc = 0x55D5;
                if g.should_yield() { return; }
                continue;
            }
            0x55CD => {
                g.tick(8); g.e = 0x07;
                g.tick(12);
                g.pc = 0x55D5;
                if g.should_yield() { return; }
                continue;
            }
            0x55D1 => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(16); g.push16(0x55D5); g.pc = 0x5769; return;
            }
            0x55D5 => {
                g.tick(16); g.push16(0x55D8); g.pc = 0x5784; return;
            }
            0x55D8 => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x55DD); g.pc = 0x5601; return;
            }
            0x55DD => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(16); g.push16(0x55E1); g.pc = 0x5775; return;
            }
            0x55E1 => {
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x55E2;
                if g.should_yield() { return; }
                continue;
            }
            0x55E2 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(16); g.push16(0x55E6); g.pc = 0x57CB; return;
            }
            0x55E6 => {
                g.tick(16); g.push16(0x55E9); g.pc = 0x54DC; return;
            }
            0x55E9 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x55EA => {
                g.tick(8); g.a = 0x00;
                g.tick(12);
                g.pc = 0x55FA;
                if g.should_yield() { return; }
                continue;
            }
            0x55EE => {
                g.tick(8); g.a = 0x01;
                g.tick(12);
                g.pc = 0x55FA;
                if g.should_yield() { return; }
                continue;
            }
            0x55F2 => {
                g.tick(8); g.a = 0x02;
                g.tick(12);
                g.pc = 0x55FA;
                if g.should_yield() { return; }
                continue;
            }
            0x55F6 => {
                g.tick(8); g.a = 0x03;
                g.tick(12);
                g.pc = 0x55FA;
                if g.should_yield() { return; }
                continue;
            }
            0x55FA => {
                g.tick(16); g.push16(0x55FD); g.pc = 0x5769; return;
            }
            0x55FD => {
                g.tick(16); g.push16(0x5600); g.pc = 0x54DC; return;
            }
            0x5600 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5601 => {
                g.tick(8); g.push16(g.de());
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0x560F);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); g.pc = g.hl(); return;
            }
            0x561F => {
                g.tick(8); g.d = 0x00;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12);
                g.pc = 0x564D;
                if g.should_yield() { return; }
                continue;
            }
            0x5624 => {
                g.tick(8); g.d = 0x00;
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12);
                g.pc = 0x564D;
                if g.should_yield() { return; }
                continue;
            }
            0x562B => {
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.e = 0x00;
                g.tick(12);
                g.pc = 0x564D;
                if g.should_yield() { return; }
                continue;
            }
            0x5632 => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.e = 0x00;
                g.tick(12);
                g.pc = 0x564D;
                if g.should_yield() { return; }
                continue;
            }
            0x5637 => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12);
                g.pc = 0x564D;
                if g.should_yield() { return; }
                continue;
            }
            0x563D => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12);
                g.pc = 0x564D;
                if g.should_yield() { return; }
                continue;
            }
            0x5641 => {
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12);
                g.pc = 0x564D;
                if g.should_yield() { return; }
                continue;
            }
            0x5647 => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12);
                g.pc = 0x564D;
                if g.should_yield() { return; }
                continue;
            }
            0x564D => {
                g.tick(12); g.a = g.read8(0xD453);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(12); g.write8(0xD453, g.a);
                g.tick(12); g.a = g.read8(0xD454);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(12); g.write8(0xD454, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5672 => {
                g.tick(12); g.set_hl(0xD44C);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x40; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5678 => {
                g.tick(12); g.set_hl(0x0007);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x5682); g.pc = 0x574A; return;
            }
            0x5682 => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(16); g.push16(0x5686); g.pc = 0x575F; return;
            }
            0x5686 => {
                g.tick(4); let v_t = g.d; g.alu_or(v_t);
                g.tick(12); g.write8(0xD452, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x568B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x568C => {
                g.tick(16); g.push16(0x568F); g.pc = 0x574A; return;
            }
            0x568F => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(16); g.push16(0x5693); g.pc = 0x5755; return;
            }
            0x5693 => {
                g.tick(4); let v_t = g.d; g.alu_or(v_t);
                g.tick(12); g.write8(0xD452, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5698 => {
                g.tick(16); g.push16(0x569B); g.pc = 0x574A; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3f_569b(g: &mut Gb) {
    loop {
        match g.pc {
            0x569B => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(16); g.push16(0x569F); g.pc = 0x575F; return;
            }
            0x569F => {
                g.tick(4); let v_t = g.d; g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12);
                g.pc = 0x56AC;
                if g.should_yield() { return; }
                continue;
            }
            0x56A3 => {
                g.tick(16); g.push16(0x56A6); g.pc = 0x574A; return;
            }
            0x56A6 => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(16); g.push16(0x56AA); g.pc = 0x5755; return;
            }
            0x56AA => {
                g.tick(4); let v_t = g.d; g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.pc = 0x56AC;
                if g.should_yield() { return; }
            }
            0x56AC => {
                g.tick(12); g.set_hl(0x0008);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(16); g.push16(0x56B3); g.pc = 0x578E; return;
            }
            0x56B3 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x56B6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x56B5;
                if g.should_yield() { return; }
                continue;
            }
            0x56B5 => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.pc = 0x56B6;
                if g.should_yield() { return; }
            }
            0x56B6 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.op_rrca();
                g.tick(4); g.op_rrca();
                g.tick(8); g.alu_and(0x03);
                g.tick(4); let v_t = g.d; g.alu_or(v_t);
                g.tick(12); g.write8(0xD452, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x56C0 => {
                g.tick(16); g.push16(0x56C3); g.pc = 0x575F; return;
            }
            0x56C3 => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12);
                g.pc = 0x56CA;
                if g.should_yield() { return; }
                continue;
            }
            0x56C6 => {
                g.tick(16); g.push16(0x56C9); g.pc = 0x5755; return;
            }
            0x56C9 => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.pc = 0x56CA;
                if g.should_yield() { return; }
            }
            0x56CA => {
                g.tick(16); g.push16(0x56CD); g.pc = 0x574A; return;
            }
            0x56CD => {
                g.tick(4); let v_t = g.d; g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(16); g.push16(0x56D2); g.pc = 0x5736; return;
            }
            0x56D2 => {
                g.tick(4); let v_t = g.d; g.alu_or(v_t);
                g.tick(12); g.write8(0xD452, g.a);
                g.tick(16); g.push16(0x56D9); g.pc = 0x579D; return;
            }
            0x56D9 => {
                g.tick(12); g.write8(0xD456, g.a);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x56DE;
                if g.should_yield() { return; }
                continue;
            }
            0x56DE => {
                g.tick(16); g.push16(0x56E1); g.pc = 0x5672; return;
            }
            0x56E1 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x56E2 => {
                g.tick(16); g.push16(0x56E5); g.pc = 0x575F; return;
            }
            0x56E5 => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(16); g.push16(0x56E9); g.pc = 0x574A; return;
            }
            0x56E9 => {
                g.tick(4); let v_t = g.d; g.alu_or(v_t);
                g.tick(12); g.write8(0xD452, g.a);
                g.tick(16); g.push16(0x56F0); g.pc = 0x579D; return;
            }
            0x56F0 => {
                g.tick(12); g.write8(0xD456, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x56F4 => {
                g.tick(12); g.a = g.read8(0xD44F);
                g.tick(8); g.alu_and(0x40);
                g.tick(8); g.alu_cp(0x40);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x56FF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x56FD;
                if g.should_yield() { return; }
                continue;
            }
            0x56FD => {
                g.tick(12);
                g.pc = 0x5718;
                if g.should_yield() { return; }
                continue;
            }
            0x56FF => {
                g.tick(16); g.push16(0x5702); g.pc = 0x5755; return;
            }
            0x5702 => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(16); g.push16(0x5706); g.pc = 0x578E; return;
            }
            0x5706 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5710;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5708;
                if g.should_yield() { return; }
                continue;
            }
            0x5708 => {
                g.tick(12); g.set_hl(0x5731);
                g.pc = 0x570B;
                if g.should_yield() { return; }
            }
            0x570B => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x570B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x570F;
                if g.should_yield() { return; }
                continue;
            }
            0x570F => {
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.pc = 0x5710;
                if g.should_yield() { return; }
            }
            0x5710 => {
                g.tick(16); g.push16(0x5713); g.pc = 0x574A; return;
            }
            0x5713 => {
                g.tick(4); let v_t = g.d; g.alu_or(v_t);
                g.tick(12); g.write8(0xD452, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5718 => {
                g.tick(16); g.push16(0x571B); g.pc = 0x5755; return;
            }
            0x571B => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(16); g.push16(0x571F); g.pc = 0x578E; return;
            }
            0x571F => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5729;
                    return;
                }
                g.tick(8);
                g.pc = 0x5721;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3f_5721(g: &mut Gb) {
    loop {
        match g.pc {
            0x5721 => {
                g.tick(12); g.set_hl(0x5736);
                g.pc = 0x5724;
                if g.should_yield() { return; }
            }
            0x5724 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5724;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5728;
                if g.should_yield() { return; }
                continue;
            }
            0x5728 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.pc = 0x5729;
                if g.should_yield() { return; }
            }
            0x5729 => {
                g.tick(16); g.push16(0x572C); g.pc = 0x574A; return;
            }
            0x572C => {
                g.tick(4); let v_t = g.d; g.alu_or(v_t);
                g.tick(12); g.write8(0xD452, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5736 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0x0007);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x03);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5747;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5742;
                if g.should_yield() { return; }
                continue;
            }
            0x5742 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x03);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x5747;
                if g.should_yield() { return; }
            }
            0x5747 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x574A => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0x010E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5755 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0x0002);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x0C);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x575F => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0x0009);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x0C);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5769 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0x0009);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(8); g.alu_and(0x0C);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5775 => {
                g.tick(12); g.set_hl(0xD457);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(12); g.a = g.read8(0xD44D);
                g.tick(8); g.alu_and(0x1F);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5781;
                if g.should_yield() { return; }
                continue;
            }
            0x5781 => {
                g.tick(8); g.write8(g.hl(), 0x00);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5784 => {
                g.tick(12); g.a = g.read8(0xD44D);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); g.op_rrca();
                g.tick(8); g.alu_and(0x03);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x578E => {
                g.tick(12); g.set_hl(0xD458);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(12); g.a = g.read8(0xD44F);
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x579A;
                if g.should_yield() { return; }
                continue;
            }
            0x579A => {
                g.tick(8); g.write8(g.hl(), 0x00);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x579D => {
                g.tick(16); g.push16(0x57A0); g.pc = 0x57B2; return;
            }
            0x57A0 => {
                g.tick(12); g.a = g.read8(0xD458);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(12); g.write8(0xD458, g.a);
                g.tick(8); g.alu_add(0x20);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x57AF); g.pc = 0x5907; return;
            }
            0x57AF => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x57B2 => {
                g.tick(12); g.a = g.read8(0xD44F);
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xD44F);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x07);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.a = 0x01;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57C9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57C5;
                if g.should_yield() { return; }
                continue;
            }
            0x57C5 => {
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x57C5;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x57C9;
                if g.should_yield() { return; }
                continue;
            }
            0x57C9 => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x57CB => {
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(12); g.set_hl(0x57E3);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(12); g.set_hl(0x0104);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x57F3 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_bc(0xC390);
                g.tick(12); g.a = g.read8(0xD454);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xD453);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.set_hl(0x580B);
                g.tick(16); g.push16(0x5807); g.pc = 0x5814; return;
            }
            0x5807 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5814 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.alu_add(0x10);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.alu_add(0x08);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.pc = 0x581D;
                if g.should_yield() { return; }
            }
            0x581D => {
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x581D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5830;
                if g.should_yield() { return; }
                continue;
            }
            0x5830 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5831 => {
                g.tick(12); g.set_hl(0x8FF0);
                g.tick(12); g.set_de(0x583D);
                g.tick(12); g.set_bc(0x3F01);
                g.tick(16);
                g.pc = 0x00E3;
                return;
            }
            0x5845 => {
                g.tick(12); g.set_hl(0x8FE0);
                g.tick(12); g.set_de(0x586B);
                g.tick(12); g.set_bc(0x3F01);
                g.tick(16);
                g.pc = 0x00E3;
                return;
            }
            0x58AB => {
                g.tick(12); g.set_de(0x67EF);
                g.tick(12); g.set_bc(0x3F0C);
                g.tick(12); g.set_hl(0x80C0);
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x58B8); g.pc = 0x00C8; return;
            }
            0x58B8 => {
                g.tick(12); g.set_de(0x68AF);
                g.tick(12); g.set_hl(0x88C0);
                g.tick(8); g.a = g.read8(0xFFFC);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x58C9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x58C3;
                if g.should_yield() { return; }
                continue;
            }
            0x58C3 => {
                g.tick(12); g.set_de(0x68AF);
                g.tick(12); g.set_hl(0x8CC0);
                g.pc = 0x58C9;
                if g.should_yield() { return; }
            }
            0x58C9 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(16); g.push16(0x58CD); g.pc = 0x00C8; return;
            }
            0x58CD => {
                g.tick(16); g.push16(0x58D0); g.pc = 0x5831; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3f_58d0(g: &mut Gb) {
    loop {
        match g.pc {
            0x58D0 => {
                g.tick(16); g.push16(0x58D3); g.pc = 0x5845; return;
            }
            0x58D3 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x58D4 => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0x3A);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x58DA;
                if g.should_yield() { return; }
                continue;
            }
            0x58DA => {
                g.tick(16); g.push16(0x58DD); g.pc = 0x1542; return;
            }
            0x58DD => {
                g.tick(16); g.push16(0x58E0); g.pc = 0x4FF2; return;
            }
            0x58E0 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x58E1 => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0x5A);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x58E7;
                if g.should_yield() { return; }
                continue;
            }
            0x58E7 => {
                g.tick(16); g.push16(0x58EA); g.pc = 0x1542; return;
            }
            0x58EA => {
                g.tick(16); g.push16(0x58ED); g.pc = 0x4FF2; return;
            }
            0x58ED => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x58EE => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0x58);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x58F4;
                if g.should_yield() { return; }
                continue;
            }
            0x58F4 => {
                g.tick(16); g.push16(0x58F7); g.pc = 0x1542; return;
            }
            0x58F7 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x58F8 => {
                g.tick(16); g.push16(0x58FB); g.pc = 0x0B06; return;
            }
            0x58FB => {
                g.tick(16); g.push16(0x58FE); g.pc = 0x231C; return;
            }
            0x58FE => {
                g.tick(16); g.push16(0x5901); g.pc = 0x3DDB; return;
            }
            0x5901 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5907 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.alu_and(0x3F);
                g.tick(8); g.alu_cp(0x20);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5913;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x590E;
                if g.should_yield() { return; }
                continue;
            }
            0x590E => {
                g.tick(16); g.push16(0x5911); g.pc = 0x591C; return;
            }
            0x5911 => {
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5913 => {
                g.tick(8); g.alu_and(0x1F);
                g.tick(16); g.push16(0x5918); g.pc = 0x591C; return;
            }
            0x5918 => {
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x591C => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0x5938);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(12); g.set_hl(0x0000);
                g.pc = 0x592B;
                if g.should_yield() { return; }
            }
            0x592B => {
                g.tick(8);
                let v_r = g.cb_srl(g.a); g.a = v_r;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5930;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x592F;
                if g.should_yield() { return; }
                continue;
            }
            0x592F => {
                g.tick(8); g.alu_add_hl(g.de());
                g.pc = 0x5930;
                if g.should_yield() { return; }
            }
            0x5930 => {
                g.tick(8);
                let v_r = g.cb_sla(g.e); g.e = v_r;
                g.tick(8);
                let v_r = g.cb_rl(g.d); g.d = v_r;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x592B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5937;
                if g.should_yield() { return; }
                continue;
            }
            0x5937 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5978 => {
                g.tick(12); g.set_hl(0x599C);
                g.tick(12); g.a = g.read8(0xD470);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.pc = 0x597F;
                if g.should_yield() { return; }
            }
            0x597F => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x597F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5984;
                if g.should_yield() { return; }
                continue;
            }
            0x5984 => {
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(12); g.set_hl(0x59A6);
                g.tick(12); g.a = g.read8(0xD46F);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.set_bc(0x0006);
                g.pc = 0x5990;
                if g.should_yield() { return; }
            }
            0x5990 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5997;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5994;
                if g.should_yield() { return; }
                continue;
            }
            0x5994 => {
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12);
                g.pc = 0x5990;
                if g.should_yield() { return; }
                continue;
            }
            0x5997 => {
                g.tick(8); g.d = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x59D0 => {
                g.tick(8); g.a = g.read8(0xFFBA);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(12); g.write8(0xD448, g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x59DF); g.pc = 0x59E4; return;
            }
            0x59DF => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x59E4 => {
                g.tick(16); g.push16(0x59E7); g.pc = 0x5A2C; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3f_59e7(g: &mut Gb) {
    loop {
        match g.pc {
            0x59E7 => {
                g.tick(12); g.set_hl(0x60E3);
                g.tick(8); g.b = 0x1C;
                g.tick(16); g.push16(0x59EF); g.pc = 0x3E84; return;
            }
            0x59EF => {
                g.tick(16); g.push16(0x59F2); g.pc = 0x59FF; return;
            }
            0x59F2 => {
                g.tick(16); g.push16(0x59F5); g.pc = 0x5A46; return;
            }
            0x59F5 => {
                g.tick(16); g.push16(0x59F8); g.pc = 0x5A9A; return;
            }
            0x59F8 => {
                g.tick(16); g.push16(0x59FB); g.pc = 0x5A2C; return;
            }
            0x59FB => {
                g.tick(16); g.push16(0x59FE); g.pc = 0x3E03; return;
            }
            0x59FE => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x59FF => {
                g.tick(12); g.set_hl(0xD44D);
                g.tick(12); g.set_bc(0x0011);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x5A09); g.pc = 0x166E; return;
            }
            0x5A09 => {
                g.tick(12); g.set_hl(0xCC97);
                g.tick(12); g.set_bc(0x0021);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x5A13); g.pc = 0x166E; return;
            }
            0x5A13 => {
                g.tick(16); g.push16(0x5A16); g.pc = 0x615C; return;
            }
            0x5A16 => {
                g.tick(12); g.set_hl(0x0064);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xD451, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xD452, g.a);
                g.tick(8); g.a = 0x07;
                g.tick(12); g.write8(0xD454, g.a);
                g.tick(8); g.a = 0x06;
                g.tick(12); g.write8(0xD455, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A2C => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.set_hl(0xC40A);
                g.tick(12); g.set_bc(0x0505);
                g.tick(16); g.push16(0x5A38); g.pc = 0x16F0; return;
            }
            0x5A38 => {
                g.tick(16); g.push16(0x5A3B); g.pc = 0x3DDB; return;
            }
            0x5A3B => {
                g.tick(16); g.push16(0x5A3E); g.pc = 0x231C; return;
            }
            0x5A3E => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x5A45); g.pc = 0x3DDB; return;
            }
            0x5A45 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A46 => {
                g.tick(12); g.a = g.read8(0xD448);
                g.tick(8); g.alu_cp(0x1D);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5A4F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5A4D;
                if g.should_yield() { return; }
                continue;
            }
            0x5A4D => {
                g.tick(8); g.a = 0x00;
                g.pc = 0x5A4F;
                if g.should_yield() { return; }
            }
            0x5A4F => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0x5A5E);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(16); g.push16(0x5A5D); g.pc = 0x60D0; return;
            }
            0x5A5D => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A8C => {
                g.tick(8); g.alu_adc(0x64);
                g.tick(16); g.sp = g.alu_add_sp(0x64);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4); let v_t = g.l; g.h = v_t;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5AF9;
                    return;
                }
                g.tick(8);
                g.pc = 0x5A94;
                if g.should_yield() { return; }
                continue;
            }
            0x5A94 => {
                g.tick(8); g.a = 0x65;
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); let v_t = g.l; g.h = v_t;
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.pc = 0x5A9A;
                if g.should_yield() { return; }
            }
            0x5A9A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x5AA0); g.pc = 0x6046; return;
            }
            0x5AA0 => {
                g.tick(16); g.push16(0x5AA3); g.pc = 0x5AD5; return;
            }
            0x5AA3 => {
                g.tick(16); g.push16(0x5AA6); g.pc = 0x5AD6; return;
            }
            0x5AA6 => {
                g.tick(16); g.push16(0x5AA9); g.pc = 0x5AD5; return;
            }
            0x5AA9 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x5AB0); g.pc = 0x5AB4; return;
            }
            0x5AB0 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5A9A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5AB3;
                if g.should_yield() { return; }
                continue;
            }
            0x5AB3 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5AB4 => {
                g.tick(16); g.push16(0x5AB7); g.pc = 0x3DDB; return;
            }
            0x5AB7 => {
                g.tick(16); g.push16(0x5ABA); g.pc = 0x5AC4; return;
            }
            0x5ABA => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5ABC;
                if g.should_yield() { return; }
                continue;
            }
            0x5ABC => {
                g.tick(16); g.push16(0x5ABF); g.pc = 0x381E; return;
            }
            0x5ABF => {
                g.tick(8); g.a = g.read8(0xFFB3);
                g.tick(8); g.alu_and(0x03);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5AC4 => {
                g.tick(12); g.set_hl(0xD451);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5AD0;
                    return;
                }
                g.tick(8);
                g.pc = 0x5ACA;
                if g.should_yield() { return; }
                continue;
            }
            0x5ACA => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5AD2;
                    return;
                }
                g.tick(8);
                g.pc = 0x5ACF;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3f_5acf(g: &mut Gb) {
    loop {
        match g.pc {
            0x5ACF => {
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.pc = 0x5AD0;
                if g.should_yield() { return; }
            }
            0x5AD0 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5AD2 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5AD5 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5AD6 => {
                g.tick(12); g.set_bc(0xCC98);
                g.tick(8); g.a = 0x04;
                g.pc = 0x5ADB;
                if g.should_yield() { return; }
            }
            0x5ADB => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0x0000);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B26;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5AE5;
                if g.should_yield() { return; }
                continue;
            }
            0x5AE5 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD459, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD45A, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD45B, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD456, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD457, g.a);
                g.pc = 0x5AF9;
                if g.should_yield() { return; }
            }
            0x5AF9 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD458, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD45C, g.a);
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x5B05); g.pc = 0x5B7E; return;
            }
            0x5B05 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(12); g.set_hl(0x0001);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.a = g.read8(0xD459);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD45A);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD45B);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD456);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD457);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD458);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD45C);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x5B26;
                if g.should_yield() { return; }
            }
            0x5B26 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(12); g.set_hl(0x0008);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5ADB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B31;
                if g.should_yield() { return; }
                continue;
            }
            0x5B31 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B32 => {
                g.tick(12); g.set_hl(0xCC98);
                g.tick(12); g.set_de(0x0008);
                g.tick(8); g.c = 0x04;
                g.pc = 0x5B3A;
                if g.should_yield() { return; }
            }
            0x5B3A => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B44;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B3E;
                if g.should_yield() { return; }
                continue;
            }
            0x5B3E => {
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B3A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B42;
                if g.should_yield() { return; }
                continue;
            }
            0x5B42 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B44 => {
                g.tick(12); g.a = g.read8(0xCC97);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCC97, g.a);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(16); g.push16(0x5B4F); g.pc = 0x60C3; return;
            }
            0x5B4F => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(16); g.push16(0x5B53); g.pc = 0x60C3; return;
            }
            0x5B53 => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(16); g.push16(0x5B5A); g.pc = 0x60C3; return;
            }
            0x5B5A => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(16); g.push16(0x5B5E); g.pc = 0x60C3; return;
            }
            0x5B5E => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(16); g.push16(0x5B62); g.pc = 0x60C3; return;
            }
            0x5B62 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B65 => {
                g.tick(16); g.push16(0x5B68); g.pc = 0x60C3; return;
            }
            0x5B68 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.set_hl(0xCC98);
                g.tick(12); g.set_de(0x0008);
                g.tick(8); g.c = 0x04;
                g.pc = 0x5B71;
                if g.should_yield() { return; }
            }
            0x5B71 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B7B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B75;
                if g.should_yield() { return; }
                continue;
            }
            0x5B75 => {
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5B71;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B79;
                if g.should_yield() { return; }
                continue;
            }
            0x5B79 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B7B => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5B7E => {
                g.tick(12); g.a = g.read8(0xD459);
                g.tick(8); g.alu_cp(0x23);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x5B87;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B85;
                if g.should_yield() { return; }
                continue;
            }
            0x5B85 => {
                g.tick(8); g.a = 0x04;
                g.pc = 0x5B87;
                if g.should_yield() { return; }
            }
            0x5B87 => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0x5BC9);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.a = g.read8(0xD45A);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0xE0);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5BA1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5B9F;
                if g.should_yield() { return; }
                continue;
            }
            0x5B9F => {
                g.tick(12);
                g.pc = 0x5BAA;
                if g.should_yield() { return; }
                continue;
            }
            0x5BA1 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD45A, g.a);
                g.tick(12); g.write8(0xD45B, g.a);
                g.tick(12);
                g.pc = 0x5B7E;
                if g.should_yield() { return; }
                continue;
            }
            0x5BAA => {
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x5BAE); g.pc = 0x5D62; return;
            }
            0x5BAE => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5BC8;
                    return;
                }
                g.tick(8);
                g.pc = 0x5BB3;
                if g.should_yield() { return; }
                continue;
            }
            0x5BB3 => {
                g.tick(12); g.a = g.read8(0xD45B);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD45B, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5BC8;
                    return;
                }
                g.tick(8);
                g.pc = 0x5BBD;
                if g.should_yield() { return; }
                continue;
            }
            0x5BBD => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD45B, g.a);
                g.tick(12); g.a = g.read8(0xD45A);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD45A, g.a);
                g.pc = 0x5BC8;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3f_5bc8(g: &mut Gb) {
    loop {
        match g.pc {
            0x5BC8 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5D62 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x5D64;
                if g.should_yield() { return; }
                continue;
            }
            0x5D64 => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0x5DB8);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x5D7A); g.pc = 0x5D98; return;
            }
            0x5D7A => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.pc = 0x5D7C;
                if g.should_yield() { return; }
            }
            0x5D7C => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.a = g.read8(0xD456);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.pc = 0x5D82;
                if g.should_yield() { return; }
            }
            0x5D82 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5D8A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5D88;
                if g.should_yield() { return; }
                continue;
            }
            0x5D88 => {
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x5D8A;
                if g.should_yield() { return; }
            }
            0x5D8A => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5D82;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5D8E;
                if g.should_yield() { return; }
                continue;
            }
            0x5D8E => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0x0014);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x5D7C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5D97;
                if g.should_yield() { return; }
                continue;
            }
            0x5D97 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5D98 => {
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.a = g.read8(0xD458);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD455);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_bc(0x0014);
                g.tick(16); g.push16(0x5DAA); g.pc = 0x3A74; return;
            }
            0x5DAA => {
                g.tick(12); g.a = g.read8(0xD457);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xD454);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.b = 0x00;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6031 => {
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0x6572);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6046 => {
                g.tick(16); g.push16(0x6049); g.pc = 0x6066; return;
            }
            0x6049 => {
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x604A;
                if g.should_yield() { return; }
                continue;
            }
            0x604A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD44F, g.a);
                g.pc = 0x604E;
                if g.should_yield() { return; }
            }
            0x604E => {
                g.tick(16); g.push16(0x6051); g.pc = 0x60C3; return;
            }
            0x6051 => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0x6071);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(16); g.push16(0x605F); g.pc = 0x3E98; return;
            }
            0x605F => {
                g.tick(12); g.a = g.read8(0xD44F);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x604E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x6065;
                if g.should_yield() { return; }
                continue;
            }
            0x6065 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6066 => {
                g.tick(12); g.a = g.read8(0xD453);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x606B;
                if g.should_yield() { return; }
                continue;
            }
            0x606B => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xD453, g.a);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x608F => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6090 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD451, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD452, g.a);
                g.tick(12);
                g.pc = 0x60A9;
                if g.should_yield() { return; }
                continue;
            }
            0x609C => {
                g.tick(16); g.push16(0x609F); g.pc = 0x60C3; return;
            }
            0x609F => {
                g.tick(12); g.write8(0xD451, g.a);
                g.tick(16); g.push16(0x60A5); g.pc = 0x60C3; return;
            }
            0x60A5 => {
                g.tick(12); g.write8(0xD452, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x60A9 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xD44F, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x60AF => {
                g.tick(16); g.push16(0x60B2); g.pc = 0x60C3; return;
            }
            0x60B2 => {
                g.tick(12); g.write8(0xD453, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x60B6 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x60B7 => {
                g.tick(16); g.push16(0x60BA); g.pc = 0x60C3; return;
            }
            0x60BA => {
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(16); g.push16(0x60BE); g.pc = 0x60C3; return;
            }
            0x60BE => {
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(16); g.push16(0x60C2); g.pc = 0x60D0; return;
            }
            0x60C2 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x60C3 => {
                g.tick(8); g.push16(g.hl());
                g.pc = 0x60C4;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

