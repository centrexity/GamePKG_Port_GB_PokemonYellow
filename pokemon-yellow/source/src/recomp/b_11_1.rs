// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x11 (part 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_11_6ad2(g: &mut Gb) {
    loop {
        match g.pc {
            0x6AD2 => {
                g.tick(12); g.a = g.read8(0xCD38);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(16); g.push16(0x6ADB); g.pc = 0x6AE4; return;
                }
                g.tick(12);
                g.pc = 0x6ADB;
                if g.should_yield() { return; }
                continue;
            }
            0x6ADB => {
                g.tick(4); let v_t = g.b; g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6ADE;
                if g.should_yield() { return; }
                continue;
            }
            0x6ADE => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xD667, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x6AE4 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD6FF, g.a);
                g.tick(12); g.write8(0xD119, g.a);
                g.tick(16);
                g.pc = 0x0FD6;
                return;
            }
            0x6BF3 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD71D, g.a);
                g.tick(12); g.a = g.read8(0xD72C);
                g.tick(8);
                let v_t = g.a; g.cb_bit(4, v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6BFD;
                if g.should_yield() { return; }
                continue;
            }
            0x6BFD => {
                g.tick(16); g.push16(0x6C00); g.pc = 0x34BC; return;
            }
            0x6C00 => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x6C01;
                if g.should_yield() { return; }
                continue;
            }
            0x6C01 => {
                g.tick(12); g.a = g.read8(0xCD3D);
                g.tick(12); g.write8(0xD71D, g.a);
                g.tick(12); g.set_hl(0xD72C);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x10; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xD731);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x10; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

