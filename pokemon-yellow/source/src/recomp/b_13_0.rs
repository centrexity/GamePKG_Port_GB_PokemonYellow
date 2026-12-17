// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x13 (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_13_7e85(g: &mut Gb) {
    loop {
        match g.pc {
            0x7E85 => {
                g.tick(16); g.push16(0x7E88); g.pc = 0x3C29; return;
            }
            0x7E88 => {
                g.tick(8); g.a = g.read8(0xFFAA);
                g.tick(8); g.alu_cp(0x02);
                g.tick(8); g.a = 0x08;
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x7E92;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x7E90;
                if g.should_yield() { return; }
                continue;
            }
            0x7E90 => {
                g.tick(8); g.a = 0x0C;
                g.pc = 0x7E92;
                if g.should_yield() { return; }
            }
            0x7E92 => {
                g.tick(8); g.write8(0xFF8D, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF8C, g.a);
                g.tick(16); g.push16(0x7E9B); g.pc = 0x3490; return;
            }
            0x7E9B => {
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(0, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7EA3;
                if g.should_yield() { return; }
                continue;
            }
            0x7EA3 => {
                g.tick(12); g.set_hl(0xC214);
                g.tick(8); g.a = 0x08;
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.a = 0x0A;
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x08;
                g.tick(12); g.write8(0xC119, g.a);
                g.tick(8); g.a = g.read8(0xFFAA);
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x7EB6;
                if g.should_yield() { return; }
                continue;
            }
            0x7EB6 => {
                g.tick(8); g.a = 0x07;
                g.tick(12); g.write8(0xC215, g.a);
                g.tick(8); g.a = 0x0C;
                g.tick(12); g.write8(0xC119, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x7EF2 => {
                g.tick(16);
                g.pc = 0x7E85;
                if g.should_yield() { return; }
                continue;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

