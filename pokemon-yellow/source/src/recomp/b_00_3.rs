// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x00 (part 3).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_00_1578(g: &mut Gb) {
    loop {
        match g.pc {
            0x1578 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x157C => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xD449);
                g.tick(16); g.push16(0x1587); g.pc = 0x3E7E; return;
            }
            0x1587 => {
                g.tick(12); g.set_hl(0xD44A);
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); g.a = g.read8(g.bc());
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_t = g.b; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.c; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x1597); g.pc = 0x3E7E; return;
            }
            0x1597 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x159B => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x3F;
                g.tick(16); g.push16(0x15A4); g.pc = 0x3E7E; return;
            }
            0x15A4 => {
                g.tick(16); g.push16(0x15A7); g.pc = 0x52A1; return;
            }
            0x15A7 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x15AB); g.pc = 0x3E7E; return;
            }
            0x15AB => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x15AC => {
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = g.read8(0xFFF4);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x15C1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x15B2;
                if g.should_yield() { return; }
                continue;
            }
            0x15B2 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = g.read8(0xFF44);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.h = 0xC7;
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(8); g.a = g.read8(0xFFF4);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(8); g.h = 0xFF;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.pc = 0x15C1;
                if g.should_yield() { return; }
            }
            0x15C1 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.ime = true; g.ime_delay = 0; g.pc = g.pop16(); return;
            }
            0x15C3 => {
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(8); g.a = 0x01;
                g.tick(16); g.push16(0x15CB); g.pc = 0x3E7E; return;
            }
            0x15CB => {
                g.tick(16); g.push16(0x15CE); g.pc = 0x4AAA; return;
            }
            0x15CE => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(16); g.push16(0x15D3); g.pc = 0x3E7E; return;
            }
            0x15D3 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x15D4 => {
                g.tick(12); g.write8(0xD122, g.a);
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(12); g.a = g.read8(0xD122);
                g.tick(16); g.push16(0x15E0); g.pc = 0x3E7E; return;
            }
            0x15E0 => {
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x15EE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x15EA;
                if g.should_yield() { return; }
                continue;
            }
            0x15EA => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x15EF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x15EE;
                if g.should_yield() { return; }
                continue;
            }
            0x15EE => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.pc = 0x15EF;
                if g.should_yield() { return; }
            }
            0x15EF => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x15EF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x15F6;
                if g.should_yield() { return; }
                continue;
            }
            0x15F6 => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x15EF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x15F9;
                if g.should_yield() { return; }
                continue;
            }
            0x15F9 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x15FD); g.pc = 0x3E7E; return;
            }
            0x15FD => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x15FE => {
                g.tick(8); g.a = g.read8(0xFFBA);
                g.tick(8); g.push16(g.af());
                g.pc = 0x1601;
                if g.should_yield() { return; }
            }
            0x1601 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(16); g.push16(0x160B); g.pc = 0x3E7E; return;
            }
            0x160B => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.write8(0xFFC7, g.a);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.write8(0xFFC8, g.a);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(8); g.write8(0xFFC9, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(8); g.write8(0xFFCA, g.a);
                g.pc = 0x1617;
                if g.should_yield() { return; }
            }
            0x1617 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x08);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x1629;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x161C;
                if g.should_yield() { return; }
                continue;
            }
            0x161C => {
                g.tick(8); g.write8(0xFFC6, g.a);
                g.tick(16); g.push16(0x1621); g.pc = 0x1E64; return;
            }
            0x1621 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x1625); g.pc = 0x3E7E; return;
            }
            0x1625 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1629 => {
                g.tick(8); g.a = 0x08;
                g.tick(8); g.write8(0xFFC6, g.a);
                g.tick(16); g.push16(0x1630); g.pc = 0x1E64; return;
            }
            0x1630 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_sub(0x08);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12);
                g.pc = 0x1617;
                if g.should_yield() { return; }
                continue;
            }
            0x1636 => {
                g.tick(8); g.a = g.read8(0xFFBA);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(16); g.push16(0x1643); g.pc = 0x3E7E; return;
            }
            0x1643 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.write8(0xFFCC, g.a);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.write8(0xFFCD, g.a);
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(8); g.write8(0xFFCE, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(8); g.write8(0xFFCF, g.a);
                g.pc = 0x164F;
                if g.should_yield() { return; }
            }
            0x164F => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_cp(0x08);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x1661;
                    return;
                }
                g.tick(8);
                g.pc = 0x1654;
                if g.should_yield() { return; }
                continue;
            }
            0x1654 => {
                g.tick(8); g.write8(0xFFCB, g.a);
                g.tick(16); g.push16(0x1659); g.pc = 0x1E64; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_1659(g: &mut Gb) {
    loop {
        match g.pc {
            0x1659 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x165D); g.pc = 0x3E7E; return;
            }
            0x165D => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1661 => {
                g.tick(8); g.a = 0x08;
                g.tick(8); g.write8(0xFFCB, g.a);
                g.tick(16); g.push16(0x1668); g.pc = 0x1E64; return;
            }
            0x1668 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.alu_sub(0x08);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12);
                g.pc = 0x164F;
                return;
            }
            0x166E => {
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1677;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1673;
                if g.should_yield() { return; }
                continue;
            }
            0x1673 => {
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1678;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1677;
                if g.should_yield() { return; }
                continue;
            }
            0x1677 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.pc = 0x1678;
                if g.should_yield() { return; }
            }
            0x1678 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.pc = 0x1679;
                if g.should_yield() { return; }
            }
            0x1679 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1679;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x167D;
                if g.should_yield() { return; }
                continue;
            }
            0x167D => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1679;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1680;
                if g.should_yield() { return; }
                continue;
            }
            0x1680 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1681 => {
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(16); g.push16(0x168A); g.pc = 0x3E7E; return;
            }
            0x168A => {
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(16); g.push16(0x168F); g.pc = 0x3E7E; return;
            }
            0x168F => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1692 => {
                g.tick(8); g.a = 0x7F;
                g.tick(12); g.set_de(0x0014);
                g.pc = 0x1697;
                if g.should_yield() { return; }
            }
            0x1697 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.push16(g.bc());
                g.pc = 0x1699;
                if g.should_yield() { return; }
            }
            0x1699 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1699;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x169D;
                if g.should_yield() { return; }
                continue;
            }
            0x169D => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1697;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x16A3;
                if g.should_yield() { return; }
                continue;
            }
            0x16A3 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x16A4 => {
                g.tick(8); g.c = 0x06;
                g.tick(12); g.set_hl(0x0000);
                g.tick(12); g.set_de(0xC3A0);
                g.tick(16); g.push16(0x16AF); g.pc = 0x16CA; return;
            }
            0x16AF => {
                g.tick(16); g.push16(0x16B2); g.pc = 0x1E64; return;
            }
            0x16B2 => {
                g.tick(12); g.set_hl(0x0600);
                g.tick(12); g.set_de(0xC418);
                g.tick(16); g.push16(0x16BB); g.pc = 0x16CA; return;
            }
            0x16BB => {
                g.tick(16); g.push16(0x16BE); g.pc = 0x1E64; return;
            }
            0x16BE => {
                g.tick(12); g.set_hl(0x0C00);
                g.tick(12); g.set_de(0xC490);
                g.tick(16); g.push16(0x16C7); g.pc = 0x16CA; return;
            }
            0x16C7 => {
                g.tick(16);
                g.pc = 0x1E64;
                return;
            }
            0x16CA => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.write8(0xFFC2, g.a);
                g.tick(16); g.push16(0x16D0); g.pc = 0x1AB6; return;
            }
            0x16D0 => {
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(8); g.write8(0xFFC3, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(8); g.write8(0xFFC4, g.a);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(8); g.write8(0xFFC5, g.a);
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.write8(0xFFC1, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x16DD => {
                g.tick(12); g.set_bc(0x0168);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(8); g.a = 0x7F;
                g.pc = 0x16E6;
                if g.should_yield() { return; }
            }
            0x16E6 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x16E6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x16EA;
                if g.should_yield() { return; }
                continue;
            }
            0x16EA => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x16E6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x16ED;
                if g.should_yield() { return; }
                continue;
            }
            0x16ED => {
                g.tick(16);
                g.pc = 0x3DDB;
                return;
            }
            0x16F0 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = 0x79;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(16); g.push16(0x16F8); g.pc = 0x171D; return;
            }
            0x16F8 => {
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_de(0x0014);
                g.tick(8); g.alu_add_hl(g.de());
                g.pc = 0x16FF;
                if g.should_yield() { return; }
            }
            0x16FF => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.a = 0x7C;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x7F;
                g.tick(16); g.push16(0x1708); g.pc = 0x171D; return;
            }
            0x1708 => {
                g.tick(8); g.write8(g.hl(), 0x7C);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_de(0x0014);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x16FF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1712;
                if g.should_yield() { return; }
                continue;
            }
            0x1712 => {
                g.tick(8); g.a = 0x7D;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x7A;
                g.tick(16); g.push16(0x171A); g.pc = 0x171D; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_171a(g: &mut Gb) {
    loop {
        match g.pc {
            0x171A => {
                g.tick(8); g.write8(g.hl(), 0x7E);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x171D => {
                g.tick(4); let v_t = g.c; g.d = v_t;
                g.pc = 0x171E;
                if g.should_yield() { return; }
            }
            0x171E => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x171E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1722;
                if g.should_yield() { return; }
                continue;
            }
            0x1722 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1723 => {
                g.tick(8); g.push16(g.hl());
                g.pc = 0x1724;
                if g.should_yield() { return; }
            }
            0x1724 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.alu_cp(0x50);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x172D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1729;
                if g.should_yield() { return; }
                continue;
            }
            0x1729 => {
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x172D => {
                g.tick(8); g.alu_cp(0x4E);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1743;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1731;
                if g.should_yield() { return; }
                continue;
            }
            0x1731 => {
                g.tick(12); g.set_bc(0x0028);
                g.tick(8); g.a = g.read8(0xFFFA);
                g.tick(8);
                let v_t = g.a; g.cb_bit(2, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x173D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x173A;
                if g.should_yield() { return; }
                continue;
            }
            0x173A => {
                g.tick(12); g.set_bc(0x0014);
                g.pc = 0x173D;
                if g.should_yield() { return; }
            }
            0x173D => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(16);
                g.pc = 0x17B6;
                if g.should_yield() { return; }
                continue;
            }
            0x1743 => {
                g.tick(8); g.alu_cp(0x4F);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x174F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1747;
                if g.should_yield() { return; }
                continue;
            }
            0x1747 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_hl(0xC4E1);
                g.tick(8); g.push16(g.hl());
                g.tick(16);
                g.pc = 0x17B6;
                if g.should_yield() { return; }
                continue;
            }
            0x174F => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.pc = 0x1750;
                if g.should_yield() { return; }
            }
            0x1750 => {
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x17BA;
                    return;
                }
                g.tick(12);
                g.pc = 0x1753;
                if g.should_yield() { return; }
                continue;
            }
            0x1753 => {
                g.tick(8); g.alu_cp(0x4C);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x18E3;
                    return;
                }
                g.tick(12);
                g.pc = 0x1758;
                if g.should_yield() { return; }
                continue;
            }
            0x1758 => {
                g.tick(8); g.alu_cp(0x4B);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x18D1;
                    return;
                }
                g.tick(12);
                g.pc = 0x175D;
                if g.should_yield() { return; }
                continue;
            }
            0x175D => {
                g.tick(8); g.alu_cp(0x51);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x1882;
                    return;
                }
                g.tick(12);
                g.pc = 0x1762;
                if g.should_yield() { return; }
                continue;
            }
            0x1762 => {
                g.tick(8); g.alu_cp(0x49);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x18A3;
                    return;
                }
                g.tick(12);
                g.pc = 0x1767;
                if g.should_yield() { return; }
                continue;
            }
            0x1767 => {
                g.tick(8); g.alu_cp(0x52);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x17C7;
                    return;
                }
                g.tick(12);
                g.pc = 0x176C;
                if g.should_yield() { return; }
                continue;
            }
            0x176C => {
                g.tick(8); g.alu_cp(0x53);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x17CD;
                    return;
                }
                g.tick(12);
                g.pc = 0x1771;
                if g.should_yield() { return; }
                continue;
            }
            0x1771 => {
                g.tick(8); g.alu_cp(0x54);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x17EB;
                    return;
                }
                g.tick(12);
                g.pc = 0x1776;
                if g.should_yield() { return; }
                continue;
            }
            0x1776 => {
                g.tick(8); g.alu_cp(0x5B);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x17DF;
                    return;
                }
                g.tick(12);
                g.pc = 0x177B;
                if g.should_yield() { return; }
                continue;
            }
            0x177B => {
                g.tick(8); g.alu_cp(0x5E);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x17E5;
                    return;
                }
                g.tick(12);
                g.pc = 0x1780;
                if g.should_yield() { return; }
                continue;
            }
            0x1780 => {
                g.tick(8); g.alu_cp(0x5C);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x17D9;
                    return;
                }
                g.tick(12);
                g.pc = 0x1785;
                if g.should_yield() { return; }
                continue;
            }
            0x1785 => {
                g.tick(8); g.alu_cp(0x5D);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x17D3;
                    return;
                }
                g.tick(12);
                g.pc = 0x178A;
                if g.should_yield() { return; }
                continue;
            }
            0x178A => {
                g.tick(8); g.alu_cp(0x55);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x184A;
                    return;
                }
                g.tick(12);
                g.pc = 0x178F;
                if g.should_yield() { return; }
                continue;
            }
            0x178F => {
                g.tick(8); g.alu_cp(0x56);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x17F1;
                    return;
                }
                g.tick(12);
                g.pc = 0x1794;
                if g.should_yield() { return; }
                continue;
            }
            0x1794 => {
                g.tick(8); g.alu_cp(0x57);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x187B;
                    return;
                }
                g.tick(12);
                g.pc = 0x1799;
                if g.should_yield() { return; }
                continue;
            }
            0x1799 => {
                g.tick(8); g.alu_cp(0x58);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x1863;
                    return;
                }
                g.tick(12);
                g.pc = 0x179E;
                if g.should_yield() { return; }
                continue;
            }
            0x179E => {
                g.tick(8); g.alu_cp(0x4A);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x17F7;
                    return;
                }
                g.tick(12);
                g.pc = 0x17A3;
                if g.should_yield() { return; }
                continue;
            }
            0x17A3 => {
                g.tick(8); g.alu_cp(0x5F);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x185F;
                    return;
                }
                g.tick(12);
                g.pc = 0x17A8;
                if g.should_yield() { return; }
                continue;
            }
            0x17A8 => {
                g.tick(8); g.alu_cp(0x59);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x17FD;
                    return;
                }
                g.tick(12);
                g.pc = 0x17AD;
                if g.should_yield() { return; }
                continue;
            }
            0x17AD => {
                g.tick(8); g.alu_cp(0x5A);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x1803;
                    return;
                }
                g.tick(12);
                g.pc = 0x17B2;
                if g.should_yield() { return; }
                continue;
            }
            0x17B2 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(16); g.push16(0x17B6); g.pc = 0x38C8; return;
            }
            0x17B6 => {
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(16);
                g.pc = 0x1724;
                if g.should_yield() { return; }
                continue;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_17ba(g: &mut Gb) {
    loop {
        match g.pc {
            0x17BA => {
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_de(0x17C2);
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x17C7 => {
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_de(0xD157);
                g.tick(12);
                g.pc = 0x1819;
                if g.should_yield() { return; }
                continue;
            }
            0x17CD => {
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_de(0xD349);
                g.tick(12);
                g.pc = 0x1819;
                if g.should_yield() { return; }
                continue;
            }
            0x17D3 => {
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_de(0x1826);
                g.tick(12);
                g.pc = 0x1819;
                if g.should_yield() { return; }
                continue;
            }
            0x17D9 => {
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_de(0x1823);
                g.tick(12);
                g.pc = 0x1819;
                if g.should_yield() { return; }
                continue;
            }
            0x17DF => {
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_de(0x182E);
                g.tick(12);
                g.pc = 0x1819;
                if g.should_yield() { return; }
                continue;
            }
            0x17E5 => {
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_de(0x1831);
                g.tick(12);
                g.pc = 0x1819;
                if g.should_yield() { return; }
                continue;
            }
            0x17EB => {
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_de(0x1838);
                g.tick(12);
                g.pc = 0x1819;
                if g.should_yield() { return; }
                continue;
            }
            0x17F1 => {
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_de(0x183D);
                g.tick(12);
                g.pc = 0x1819;
                if g.should_yield() { return; }
                continue;
            }
            0x17F7 => {
                g.tick(8); g.push16(g.de());
                g.tick(12); g.set_de(0x1847);
                g.tick(12);
                g.pc = 0x1819;
                if g.should_yield() { return; }
                continue;
            }
            0x17FD => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.tick(8); g.alu_xor(0x01);
                g.tick(12);
                g.pc = 0x1805;
                if g.should_yield() { return; }
                continue;
            }
            0x1803 => {
                g.tick(8); g.a = g.read8(0xFFF3);
                g.pc = 0x1805;
                if g.should_yield() { return; }
            }
            0x1805 => {
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x180E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1809;
                if g.should_yield() { return; }
                continue;
            }
            0x1809 => {
                g.tick(12); g.set_de(0xD008);
                g.tick(12);
                g.pc = 0x1819;
                if g.should_yield() { return; }
                continue;
            }
            0x180E => {
                g.tick(12); g.set_de(0x1840);
                g.pc = 0x1811;
                if g.should_yield() { return; }
            }
            0x1811 => {
                g.tick(16); g.push16(0x1814); g.pc = 0x1723; return;
            }
            0x1814 => {
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(12); g.set_de(0xCFD9);
                g.pc = 0x1819;
                if g.should_yield() { return; }
            }
            0x1819 => {
                g.tick(16); g.push16(0x181C); g.pc = 0x1723; return;
            }
            0x181C => {
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(16);
                g.pc = 0x1724;
                return;
            }
            0x184A => {
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.tick(12); g.set_hl(0x185A);
                g.tick(16); g.push16(0x1853); g.pc = 0x1919; return;
            }
            0x1853 => {
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(16);
                g.pc = 0x1724;
                return;
            }
            0x185F => {
                g.tick(8); g.write8(g.hl(), 0xE8);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1863 => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x1870;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x186B;
                if g.should_yield() { return; }
                continue;
            }
            0x186B => {
                g.tick(8); g.a = 0xEE;
                g.tick(12); g.write8(0xC4F2, g.a);
                g.pc = 0x1870;
                if g.should_yield() { return; }
            }
            0x1870 => {
                g.tick(16); g.push16(0x1873); g.pc = 0x1913; return;
            }
            0x1873 => {
                g.tick(16); g.push16(0x1876); g.pc = 0x388E; return;
            }
            0x1876 => {
                g.tick(8); g.a = 0x7F;
                g.tick(12); g.write8(0xC4F2, g.a);
                g.pc = 0x187B;
                if g.should_yield() { return; }
            }
            0x187B => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_de(0x1881);
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1882 => {
                g.tick(8); g.push16(g.de());
                g.tick(8); g.a = 0xEE;
                g.tick(12); g.write8(0xC4F2, g.a);
                g.tick(16); g.push16(0x188B); g.pc = 0x1913; return;
            }
            0x188B => {
                g.tick(16); g.push16(0x188E); g.pc = 0x388E; return;
            }
            0x188E => {
                g.tick(12); g.set_hl(0xC4A5);
                g.tick(12); g.set_bc(0x0412);
                g.tick(16); g.push16(0x1897); g.pc = 0x1692; return;
            }
            0x1897 => {
                g.tick(8); g.c = 0x14;
                g.tick(16); g.push16(0x189C); g.pc = 0x372F; return;
            }
            0x189C => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(12); g.set_hl(0xC4B9);
                g.tick(16);
                g.pc = 0x17B6;
                return;
            }
            0x18A3 => {
                g.tick(8); g.a = g.read8(0xFFFA);
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x18AE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x18A9;
                if g.should_yield() { return; }
                continue;
            }
            0x18A9 => {
                g.tick(8); g.a = 0x4E;
                g.tick(16);
                g.pc = 0x172D;
                return;
            }
            0x18AE => {
                g.tick(8); g.push16(g.de());
                g.tick(8); g.a = 0xEE;
                g.tick(12); g.write8(0xC4F2, g.a);
                g.tick(16); g.push16(0x18B7); g.pc = 0x1913; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_18b7(g: &mut Gb) {
    loop {
        match g.pc {
            0x18B7 => {
                g.tick(16); g.push16(0x18BA); g.pc = 0x388E; return;
            }
            0x18BA => {
                g.tick(12); g.set_hl(0xC469);
                g.tick(12); g.set_bc(0x0712);
                g.tick(16); g.push16(0x18C3); g.pc = 0x1692; return;
            }
            0x18C1 => {
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(8); g.d = 0x0E;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(16); g.push16(0x18C8); g.pc = 0x372F; return;
            }
            0x18C3 => {
                g.tick(8); g.c = 0x14;
                g.tick(16); g.push16(0x18C8); g.pc = 0x372F; return;
            }
            0x18C8 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_hl(0xC47D);
                g.tick(8); g.push16(g.hl());
                g.tick(16);
                g.pc = 0x17B6;
                return;
            }
            0x18D1 => {
                g.tick(8); g.a = 0xEE;
                g.tick(12); g.write8(0xC4F2, g.a);
                g.tick(16); g.push16(0x18D9); g.pc = 0x1913; return;
            }
            0x18D9 => {
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x18DD); g.pc = 0x388E; return;
            }
            0x18DD => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.a = 0x7F;
                g.tick(12); g.write8(0xC4F2, g.a);
                g.pc = 0x18E3;
                if g.should_yield() { return; }
            }
            0x18E3 => {
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x18E7); g.pc = 0x18F1; return;
            }
            0x18E7 => {
                g.tick(16); g.push16(0x18EA); g.pc = 0x18F1; return;
            }
            0x18EA => {
                g.tick(12); g.set_hl(0xC4E1);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(16);
                g.pc = 0x17B6;
                return;
            }
            0x18F1 => {
                g.tick(12); g.set_hl(0xC4B8);
                g.tick(12); g.set_de(0xC4A4);
                g.tick(8); g.b = 0x3C;
                g.pc = 0x18F9;
                if g.should_yield() { return; }
            }
            0x18F9 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x18F9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x18FF;
                if g.should_yield() { return; }
                continue;
            }
            0x18FF => {
                g.tick(12); g.set_hl(0xC4E1);
                g.tick(8); g.a = 0x7F;
                g.tick(8); g.b = 0x12;
                g.pc = 0x1906;
                if g.should_yield() { return; }
            }
            0x1906 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1906;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x190A;
                if g.should_yield() { return; }
                continue;
            }
            0x190A => {
                g.tick(8); g.b = 0x05;
                g.pc = 0x190C;
                if g.should_yield() { return; }
            }
            0x190C => {
                g.tick(16); g.push16(0x190F); g.pc = 0x1E64; return;
            }
            0x190F => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x190C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1912;
                if g.should_yield() { return; }
                continue;
            }
            0x1912 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1913 => {
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x1917); g.pc = 0x3DDB; return;
            }
            0x1917 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1919 => {
                g.tick(12); g.a = g.read8(0xD357);
                g.tick(8); g.push16(g.af());
                g.tick(8);
                g.a = g.a | 0x02;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.a = g.read8(0xFFF9);
                g.tick(4); let v_t = g.e; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD357, g.a);
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(12); g.write8(0xCC3A, g.a);
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(12); g.write8(0xCC3B, g.a);
                g.pc = 0x192E;
                if g.should_yield() { return; }
            }
            0x192E => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.alu_cp(0x50);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1938;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1933;
                if g.should_yield() { return; }
                continue;
            }
            0x1933 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xD357, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1938 => {
                g.tick(8); g.push16(g.hl());
                g.tick(8); g.alu_cp(0x17);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x1A7C;
                    return;
                }
                g.tick(12);
                g.pc = 0x193E;
                if g.should_yield() { return; }
                continue;
            }
            0x193E => {
                g.tick(8); g.alu_cp(0x0E);
                if !g.flag_c() {
                    g.tick(16);
                    g.pc = 0x1A0A;
                    return;
                }
                g.tick(12);
                g.pc = 0x1943;
                if g.should_yield() { return; }
                continue;
            }
            0x1943 => {
                g.tick(12); g.set_hl(0x1A9A);
                g.tick(8); g.push16(g.bc());
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(8); g.b = 0x00;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); g.pc = g.hl(); return;
            }
            0x1951 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(16); g.push16(0x1960); g.pc = 0x16F0; return;
            }
            0x1960 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12);
                g.pc = 0x192E;
                if g.should_yield() { return; }
                continue;
            }
            0x1963 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(16); g.push16(0x196B); g.pc = 0x1723; return;
            }
            0x196B => {
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x192E;
                if g.should_yield() { return; }
                continue;
            }
            0x1970 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(16); g.push16(0x197B); g.pc = 0x1723; return;
            }
            0x197B => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12);
                g.pc = 0x192E;
                if g.should_yield() { return; }
                continue;
            }
            0x197E => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(16); g.push16(0x198B); g.pc = 0x13AD; return;
            }
            0x198B => {
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12);
                g.pc = 0x192E;
                if g.should_yield() { return; }
                continue;
            }
            0x1990 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCC3A, g.a);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xCC3B, g.a);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(16);
                g.pc = 0x192E;
                if g.should_yield() { return; }
                continue;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_199e(g: &mut Gb) {
    loop {
        match g.pc {
            0x199E => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0xC4E1);
                g.tick(16);
                g.pc = 0x192E;
                return;
            }
            0x19A5 => {
                g.tick(12); g.a = g.read8(0xD12A);
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x1A73;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x19AD;
                if g.should_yield() { return; }
                continue;
            }
            0x19AD => {
                g.tick(8); g.a = 0xEE;
                g.tick(12); g.write8(0xC4F2, g.a);
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x19B6); g.pc = 0x388E; return;
            }
            0x19B6 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.a = 0x7F;
                g.tick(12); g.write8(0xC4F2, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16);
                g.pc = 0x192E;
                return;
            }
            0x19C0 => {
                g.tick(8); g.a = 0x7F;
                g.tick(12); g.write8(0xC4F2, g.a);
                g.tick(16); g.push16(0x19C8); g.pc = 0x18F1; return;
            }
            0x19C8 => {
                g.tick(16); g.push16(0x19CB); g.pc = 0x18F1; return;
            }
            0x19CB => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0xC4E1);
                g.tick(16);
                g.pc = 0x192E;
                return;
            }
            0x19D2 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_de(0x192E);
                g.tick(8); g.push16(g.de());
                g.tick(4); g.pc = g.hl(); return;
            }
            0x19D8 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(8); g.alu_and(0xF0);
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(8);
                g.a = g.a | 0x40;
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(16); g.push16(0x19F0); g.pc = 0x3C5B; return;
            }
            0x19F0 => {
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16);
                g.pc = 0x192E;
                return;
            }
            0x19F6 => {
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x19FA); g.pc = 0x01B9; return;
            }
            0x19FA => {
                g.tick(8); g.a = g.read8(0xFFB4);
                g.tick(8); g.alu_and(0x03);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1A05;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1A00;
                if g.should_yield() { return; }
                continue;
            }
            0x1A00 => {
                g.tick(8); g.c = 0x1E;
                g.tick(16); g.push16(0x1A05); g.pc = 0x372F; return;
            }
            0x1A05 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16);
                g.pc = 0x192E;
                return;
            }
            0x1A0A => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0x1A3D);
                g.pc = 0x1A13;
                if g.should_yield() { return; }
            }
            0x1A13 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1A1A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1A17;
                if g.should_yield() { return; }
                continue;
            }
            0x1A17 => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12);
                g.pc = 0x1A13;
                if g.should_yield() { return; }
                continue;
            }
            0x1A1A => {
                g.tick(8); g.alu_cp(0x14);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1A32;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1A1E;
                if g.should_yield() { return; }
                continue;
            }
            0x1A1E => {
                g.tick(8); g.alu_cp(0x15);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1A32;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1A22;
                if g.should_yield() { return; }
                continue;
            }
            0x1A22 => {
                g.tick(8); g.alu_cp(0x16);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1A32;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1A26;
                if g.should_yield() { return; }
                continue;
            }
            0x1A26 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(16); g.push16(0x1A2A); g.pc = 0x2238; return;
            }
            0x1A2A => {
                g.tick(16); g.push16(0x1A2D); g.pc = 0x373E; return;
            }
            0x1A2D => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(16);
                g.pc = 0x192E;
                return;
            }
            0x1A32 => {
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(16); g.push16(0x1A37); g.pc = 0x118B; return;
            }
            0x1A37 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(16);
                g.pc = 0x192E;
                return;
            }
            0x1A51 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.c; g.l = v_t;
                g.pc = 0x1A57;
                if g.should_yield() { return; }
            }
            0x1A57 => {
                g.tick(8); g.a = 0x75;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x1A5E); g.pc = 0x01B9; return;
            }
            0x1A5E => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.a = g.read8(0xFFB4);
                g.tick(8); g.alu_and(0x03);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1A6A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1A65;
                if g.should_yield() { return; }
                continue;
            }
            0x1A65 => {
                g.tick(8); g.c = 0x0A;
                g.tick(16); g.push16(0x1A6A); g.pc = 0x372F; return;
            }
            0x1A6A => {
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1A57;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1A6D;
                if g.should_yield() { return; }
                continue;
            }
            0x1A6D => {
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.l; g.c = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16);
                g.pc = 0x192E;
                return;
            }
            0x1A73 => {
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x1A77); g.pc = 0x388E; return;
            }
            0x1A77 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(16);
                g.pc = 0x192E;
                return;
            }
            0x1A7C => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.a = g.read8(0xFFB8);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.write8(0xFFB8, g.a);
                g.tick(12); g.write8(0x2000, g.a);
                g.tick(8); g.push16(g.hl());
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(16); g.push16(0x1A90); g.pc = 0x1919; return;
            }
            0x1A90 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFFB8, g.a);
                g.tick(12); g.write8(0x2000, g.a);
                g.tick(16);
                g.pc = 0x192E;
                return;
            }
            0x1AB6 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8);
                let v_r = g.cb_srl(g.h); g.h = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.h); g.h = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_srl(g.h); g.h = v_r;
                g.tick(8);
                let v_r = g.cb_rr(g.a); g.a = v_r;
                g.tick(4); let v_t = g.l; g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.h; g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_1ac9(g: &mut Gb) {
    loop {
        match g.pc {
            0x1AC9 => {
                g.tick(8); g.a = 0x7F;
                g.tick(12);
                g.pc = 0x1ACE;
                if g.should_yield() { return; }
                continue;
            }
            0x1ACE => {
                g.tick(12); g.set_de(0x0400);
                g.pc = 0x1AD1;
                if g.should_yield() { return; }
            }
            0x1AD1 => {
                g.tick(4); let v_t = g.e; g.l = v_t;
                g.pc = 0x1AD2;
                if g.should_yield() { return; }
            }
            0x1AD2 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1AD2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1AD6;
                if g.should_yield() { return; }
                continue;
            }
            0x1AD6 => {
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1AD2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1AD9;
                if g.should_yield() { return; }
                continue;
            }
            0x1AD9 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1ADA => {
                g.tick(8); g.a = g.read8(0xFFD0);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x1ADE;
                if g.should_yield() { return; }
                continue;
            }
            0x1ADE => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFD0, g.a);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1B09;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1AE5;
                if g.should_yield() { return; }
                continue;
            }
            0x1AE5 => {
                g.tick(12); g.set_hl(0xCBFC);
                g.tick(8); g.a = g.read8(0xFFD1);
                g.pc = 0x1AEA;
                if g.should_yield() { return; }
            }
            0x1AEA => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.a = g.read8(0xFFD2);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.c = 0x12;
                g.pc = 0x1AF0;
                if g.should_yield() { return; }
            }
            0x1AF0 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.a = 0x1F;
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x1AFC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1AFB;
                if g.should_yield() { return; }
                continue;
            }
            0x1AFB => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.pc = 0x1AFC;
                if g.should_yield() { return; }
            }
            0x1AFC => {
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.alu_and(0x03);
                g.tick(8); g.alu_or(0x98);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1AF0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1B05;
                if g.should_yield() { return; }
                continue;
            }
            0x1B05 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFD0, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1B09 => {
                g.tick(12); g.set_hl(0xCBFC);
                g.tick(8); g.a = g.read8(0xFFD1);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.a = g.read8(0xFFD2);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.push16(g.de());
                g.tick(16); g.push16(0x1B16); g.pc = 0x1B1B; return;
            }
            0x1B16 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.a = 0x20;
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.pc = 0x1B1B;
                if g.should_yield() { return; }
            }
            0x1B1B => {
                g.tick(8); g.c = 0x0A;
                g.pc = 0x1B1D;
                if g.should_yield() { return; }
            }
            0x1B1D => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x1F);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(8); g.alu_and(0xE0);
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1B1D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1B2F;
                if g.should_yield() { return; }
                continue;
            }
            0x1B2F => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1B30 => {
                g.tick(8); g.a = g.read8(0xFFBA);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x1B34;
                if g.should_yield() { return; }
                continue;
            }
            0x1B34 => {
                g.tick(12); g.write8(0xFFBF, (g.sp & 0xFF) as u8); g.write8(0xFFC0, (g.sp >> 8) as u8);
                g.tick(8); g.a = g.read8(0xFFBB);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1B50;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1B3C;
                if g.should_yield() { return; }
                continue;
            }
            0x1B3C => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1B5E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1B3F;
                if g.should_yield() { return; }
                continue;
            }
            0x1B3F => {
                g.tick(12); g.set_hl(0xC490);
                g.tick(8); g.sp = g.hl();
                g.tick(8); g.a = g.read8(0xFFBD);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.a = g.read8(0xFFBC);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.set_de(0x0180);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12);
                g.pc = 0x1B6E;
                if g.should_yield() { return; }
                continue;
            }
            0x1B50 => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(8); g.sp = g.hl();
                g.tick(8); g.a = g.read8(0xFFBD);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.a = g.read8(0xFFBC);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.a = 0x01;
                g.tick(12);
                g.pc = 0x1B6E;
                if g.should_yield() { return; }
                continue;
            }
            0x1B5E => {
                g.tick(12); g.set_hl(0xC418);
                g.tick(8); g.sp = g.hl();
                g.tick(8); g.a = g.read8(0xFFBD);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.a = g.read8(0xFFBC);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(12); g.set_de(0x00C0);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.a = 0x02;
                g.pc = 0x1B6E;
                if g.should_yield() { return; }
            }
            0x1B6E => {
                g.tick(8); g.write8(0xFFBB, g.a);
                g.tick(8); g.b = 0x06;
                g.pc = 0x1B72;
                if g.should_yield() { return; }
            }
            0x1B72 => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x0D;
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.l = v_t;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x1BAA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1BA9;
                if g.should_yield() { return; }
                continue;
            }
            0x1BA9 => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.pc = 0x1BAA;
                if g.should_yield() { return; }
            }
            0x1BAA => {
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1B72;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1BAD;
                if g.should_yield() { return; }
                continue;
            }
            0x1BAD => {
                g.tick(8); g.a = g.read8(0xFFBF);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.a = g.read8(0xFFC0);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.sp = g.hl();
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1BB5 => {
                g.tick(8); g.a = g.read8(0xFFC1);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x1BB9;
                if g.should_yield() { return; }
                continue;
            }
            0x1BB9 => {
                g.tick(12); g.write8(0xFFBF, (g.sp & 0xFF) as u8); g.write8(0xFFC0, (g.sp >> 8) as u8);
                g.tick(8); g.a = g.read8(0xFFC1);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.a = g.read8(0xFFC2);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.sp = g.hl();
                g.tick(8); g.a = g.read8(0xFFC3);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.a = g.read8(0xFFC4);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.a = g.read8(0xFFC5);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFC1, g.a);
                g.tick(12);
                g.pc = 0x1B72;
                if g.should_yield() { return; }
                continue;
            }
            0x1BD1 => {
                g.tick(8); g.a = g.read8(0xFFCB);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x1BD5;
                if g.should_yield() { return; }
                continue;
            }
            0x1BD5 => {
                g.tick(12); g.write8(0xFFBF, (g.sp & 0xFF) as u8); g.write8(0xFFC0, (g.sp >> 8) as u8);
                g.tick(8); g.a = g.read8(0xFFCC);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.a = g.read8(0xFFCD);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.sp = g.hl();
                g.tick(8); g.a = g.read8(0xFFCE);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.a = g.read8(0xFFCF);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.a = g.read8(0xFFCB);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFCB, g.a);
                g.pc = 0x1BEB;
                if g.should_yield() { return; }
            }
            0x1BEB => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1BEB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1C12;
                if g.should_yield() { return; }
                continue;
            }
            0x1C12 => {
                g.tick(12); g.write8(0xFFCC, (g.sp & 0xFF) as u8); g.write8(0xFFCD, (g.sp >> 8) as u8);
                g.tick(8); g.sp = g.hl();
                g.tick(12); g.write8(0xFFCE, (g.sp & 0xFF) as u8); g.write8(0xFFCF, (g.sp >> 8) as u8);
                g.tick(8); g.a = g.read8(0xFFBF);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.a = g.read8(0xFFC0);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.sp = g.hl();
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_00_1c21(g: &mut Gb) {
    loop {
        match g.pc {
            0x1C21 => {
                g.tick(8); g.a = g.read8(0xFFC6);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x1C25;
                if g.should_yield() { return; }
                continue;
            }
            0x1C25 => {
                g.tick(12); g.write8(0xFFBF, (g.sp & 0xFF) as u8); g.write8(0xFFC0, (g.sp >> 8) as u8);
                g.tick(8); g.a = g.read8(0xFFC7);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.a = g.read8(0xFFC8);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.sp = g.hl();
                g.tick(8); g.a = g.read8(0xFFC9);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.a = g.read8(0xFFCA);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.a = g.read8(0xFFC6);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFC6, g.a);
                g.pc = 0x1C3B;
                if g.should_yield() { return; }
            }
            0x1C3B => {
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(4); let v_r = g.alu_inc(g.l); g.l = v_r;
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1C3B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1C66;
                if g.should_yield() { return; }
                continue;
            }
            0x1C66 => {
                g.tick(12); g.write8(0xFFC7, (g.sp & 0xFF) as u8); g.write8(0xFFC8, (g.sp >> 8) as u8);
                g.tick(8); g.sp = g.hl();
                g.tick(12); g.write8(0xFFC9, (g.sp & 0xFF) as u8); g.write8(0xFFCA, (g.sp >> 8) as u8);
                g.tick(8); g.a = g.read8(0xFFBF);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.a = g.read8(0xFFC0);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(8); g.sp = g.hl();
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1C75 => {
                g.tick(8); g.a = g.read8(0xFFD7);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x1C79;
                if g.should_yield() { return; }
                continue;
            }
            0x1C79 => {
                g.tick(8); g.a = g.read8(0xFF44);
                g.tick(8); g.alu_cp(0x90);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x1C7E;
                if g.should_yield() { return; }
                continue;
            }
            0x1C7E => {
                g.tick(8); g.a = g.read8(0xFFD8);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.write8(0xFFD8, g.a);
                g.tick(8); g.alu_cp(0x14);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x1C86;
                if g.should_yield() { return; }
                continue;
            }
            0x1C86 => {
                g.tick(8); g.alu_cp(0x15);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1CB2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1C8A;
                if g.should_yield() { return; }
                continue;
            }
            0x1C8A => {
                g.tick(12); g.set_hl(0x9140);
                g.tick(8); g.c = 0x10;
                g.tick(12); g.a = g.read8(0xD084);
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x07);
                g.tick(12); g.write8(0xD084, g.a);
                g.tick(8); g.alu_and(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1CA4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1C9C;
                if g.should_yield() { return; }
                continue;
            }
            0x1C9C => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.op_rrca();
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1C9C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1CA2;
                if g.should_yield() { return; }
                continue;
            }
            0x1CA2 => {
                g.tick(12);
                g.pc = 0x1CAA;
                if g.should_yield() { return; }
                continue;
            }
            0x1CA4 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); g.op_rlca();
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1CA4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1CAA;
                if g.should_yield() { return; }
                continue;
            }
            0x1CAA => {
                g.tick(8); g.a = g.read8(0xFFD7);
                g.tick(4); g.op_rrca();
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x1CAE;
                if g.should_yield() { return; }
                continue;
            }
            0x1CAE => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFD8, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1CB2 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFD8, g.a);
                g.tick(12); g.a = g.read8(0xD084);
                g.tick(8); g.alu_and(0x03);
                g.tick(8); g.alu_cp(0x02);
                g.tick(12); g.set_hl(0x1CD5);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x1CC9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1CC1;
                if g.should_yield() { return; }
                continue;
            }
            0x1CC1 => {
                g.tick(12); g.set_hl(0x1CE5);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1CC9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1CC6;
                if g.should_yield() { return; }
                continue;
            }
            0x1CC6 => {
                g.tick(12); g.set_hl(0x1CF5);
                g.pc = 0x1CC9;
                if g.should_yield() { return; }
            }
            0x1CC9 => {
                g.tick(12); g.set_de(0x9030);
                g.tick(8); g.c = 0x10;
                g.pc = 0x1CCE;
                if g.should_yield() { return; }
            }
            0x1CCE => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1CCE;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1CD4;
                if g.should_yield() { return; }
                continue;
            }
            0x1CD4 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x1D05 => {
                g.tick(16); g.push16(0x1D08); g.pc = 0x1DD0; return;
            }
            0x1D08 => {
                g.tick(16); g.push16(0x1D0B); g.pc = 0x3DF2; return;
            }
            0x1D0B => {
                g.tick(8); g.c = 0x20;
                g.tick(16); g.push16(0x1D10); g.pc = 0x372F; return;
            }
            0x1D10 => {
                g.tick(4); g.ime = false; g.ime_delay = 0;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF0F, g.a);
                g.tick(8); g.write8(0xFFFF, g.a);
                g.tick(8); g.write8(0xFF43, g.a);
                g.tick(8); g.write8(0xFF42, g.a);
                g.tick(8); g.write8(0xFF01, g.a);
                g.tick(8); g.write8(0xFF02, g.a);
                g.tick(8); g.write8(0xFF4B, g.a);
                g.tick(8); g.write8(0xFF4A, g.a);
                g.tick(8); g.write8(0xFF06, g.a);
                g.tick(8); g.write8(0xFF07, g.a);
                g.tick(8); g.write8(0xFF47, g.a);
                g.tick(8); g.write8(0xFF48, g.a);
                g.tick(8); g.write8(0xFF49, g.a);
                g.tick(8); g.a = 0x80;
                g.tick(8); g.write8(0xFF40, g.a);
                g.tick(16); g.push16(0x1D33); g.pc = 0x0061; return;
            }
            0x1D33 => {
                g.tick(12); g.sp = 0xDFFF;
                g.tick(12); g.set_hl(0xC000);
                g.tick(12); g.set_bc(0x2000);
                g.pc = 0x1D3C;
                if g.should_yield() { return; }
            }
            0x1D3C => {
                g.tick(8); g.write8(g.hl(), 0x00);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.c; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x1D3C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x1D44;
                if g.should_yield() { return; }
                continue;
            }
            0x1D44 => {
                g.tick(16); g.push16(0x1D47); g.pc = 0x1DC6; return;
            }
            0x1D47 => {
                g.tick(12); g.set_hl(0xFF80);
                g.tick(12); g.set_bc(0x007E);
                g.tick(16); g.push16(0x1D50); g.pc = 0x166E; return;
            }
            0x1D50 => {
                g.tick(16); g.push16(0x1D53); g.pc = 0x0082; return;
            }
            0x1D53 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFB8, g.a);
                g.tick(12); g.write8(0x2000, g.a);
                g.tick(16); g.push16(0x1D5D); g.pc = 0x4A92; return;
            }
            0x1D5D => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFD7, g.a);
                g.tick(8); g.write8(0xFF41, g.a);
                g.tick(8); g.write8(0xFFAE, g.a);
                g.tick(8); g.write8(0xFFAF, g.a);
                g.tick(8); g.write8(0xFF0F, g.a);
                g.tick(12); g.write8(0xC0F3, g.a);
                g.tick(12); g.write8(0xC0F4, g.a);
                g.tick(8); g.a = 0x0D;
                g.tick(8); g.write8(0xFFFF, g.a);
                g.tick(8); g.a = 0x90;
                g.tick(8); g.write8(0xFFB0, g.a);
                g.tick(8); g.write8(0xFF4A, g.a);
                g.tick(8); g.a = 0x07;
                g.tick(8); g.write8(0xFF4B, g.a);
                g.tick(8); g.a = 0xFF;
                g.tick(8); g.write8(0xFFAA, g.a);
                g.tick(8); g.h = 0x98;
                g.tick(16); g.push16(0x1D85); g.pc = 0x1AC9; return;
            }
            0x1D85 => {
                g.tick(8); g.h = 0x9C;
                g.tick(16); g.push16(0x1D8A); g.pc = 0x1AC9; return;
            }
            0x1D8A => {
                g.tick(8); g.a = 0xE3;
                g.tick(8); g.write8(0xFF40, g.a);
                g.tick(8); g.a = 0x10;
                g.tick(8); g.write8(0xFF8A, g.a);
                g.tick(16); g.push16(0x1D95); g.pc = 0x1DD0; return;
            }
            0x1D95 => {
                g.tick(4); if !g.ime { g.ime_delay = 1; }
                g.tick(8); g.a = 0x40;
                g.pc = 0x1D98; if g.should_yield() { return; }
                g.tick(16); g.push16(0x1D9B); g.pc = 0x3EB4; return;
            }
            0x1D9B => {
                g.tick(8); g.a = 0x1F;
                g.tick(12); g.write8(0xC0EF, g.a);
                g.tick(12); g.write8(0xC0F0, g.a);
                g.tick(8); g.a = 0x9C;
                g.tick(8); g.write8(0xFFBD, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBC, g.a);
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(8); g.a = 0x32;
                g.tick(16); g.push16(0x1DB3); g.pc = 0x3EB4; return;
            }
            0x1DB3 => {
                g.tick(16); g.push16(0x1DB6); g.pc = 0x0061; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

