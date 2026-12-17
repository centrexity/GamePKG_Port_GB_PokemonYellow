// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x3A (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_3a_41e6(g: &mut Gb) {
    loop {
        match g.pc {
            0x41E6 => {
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x8C);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x84);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.c; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x8C);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x8C);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x8C);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x85);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(8); g.write8(0xFF83, g.a);
                g.tick(4); let v_t = g.l; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x8C);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x8C);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x83);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.c; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.c; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x8C);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x8C);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x95);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x8C);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x83);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x8C);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x92);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.c; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.c; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.l; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.c; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x83);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.l; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x8C);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x82);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x86);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x8C);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x8C);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x8A);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x84);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x87);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.l; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x86);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x8C);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x8C);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x8C);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x8F);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x8C);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x8C);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x82);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x8C);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x8C);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x8C);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(16); g.sp = g.alu_add_sp(0x8E);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.l; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.alu_sub(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_adc(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.tick(4); let v_t = g.l; g.alu_sub(v_t);
                g.tick(4); let v_t = g.b; g.alu_adc(v_t);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.c; g.alu_sub(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.c; g.alu_add(v_t);
                g.tick(4); let v_t = g.h; g.alu_add(v_t);
                g.tick(4); let v_t = g.e; g.alu_adc(v_t);
                g.pc = 0x476C;
                if g.should_yield() { return; }
            }
            0x476C => {
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD367);
                g.tick(16); g.push16(0x4776); g.pc = 0x477E; return;
            }
            0x4776 => {
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4777;
                if g.should_yield() { return; }
                continue;
            }
            0x4777 => {
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xD368);
                g.pc = 0x477E;
                if g.should_yield() { return; }
            }
            0x477E => {
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.b; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4781;
                if g.should_yield() { return; }
                continue;
            }
            0x4781 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4783 => {
                g.tick(8); g.a = 0x09;
                g.pc = 0x4785;
                if g.should_yield() { return; }
            }
            0x4785 => {
                g.tick(8); g.push16(g.af());
                g.tick(12); g.set_hl(0xC6E8);
                g.tick(12); g.set_bc(0x040D);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x4790); g.pc = 0x4A2E; return;
            }
            0x4790 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF01, g.a);
                g.tick(8); g.write8(0xFF02, g.a);
                g.tick(12); g.write8(0xD49A, g.a);
                g.tick(12); g.set_hl(0xD499);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x01; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xD497);
                g.tick(12); g.write8(0xCAE3, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCAF4, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x47A8 => {
                g.tick(12); g.a = g.read8(0xC6E8);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0x47B7);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); g.pc = g.hl(); return;
            }
            0x47DF => {
                g.tick(12); g.set_hl(0xC6E8);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x47E4 => {
                g.tick(12); g.set_hl(0xC6E8);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x47E9 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC971, g.a);
                g.tick(12); g.set_hl(0xC6E8);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x80; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x47F3 => {
                g.tick(16); g.push16(0x47F6); g.pc = 0x47DF; return;
            }
            0x47F6 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x47F7 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xC6E8, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x47FD => {
                g.tick(16); g.push16(0x4800); g.pc = 0x4981; return;
            }
            0x4800 => {
                g.tick(12); g.set_hl(0x4A3A);
                g.tick(16); g.push16(0x4806); g.pc = 0x4968; return;
            }
            0x4806 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC976, g.a);
                g.tick(12); g.write8(0xC977, g.a);
                g.tick(12); g.a = g.read8(0xCAF4);
                g.tick(12); g.write8(0xC6E9, g.a);
                g.tick(16); g.push16(0x4816); g.pc = 0x47DF; return;
            }
            0x4816 => {
                g.tick(16); g.push16(0x4819); g.pc = 0x4949; return;
            }
            0x4819 => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xCAE0, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x481F => {
                g.tick(16); g.push16(0x4822); g.pc = 0x4981; return;
            }
            0x4822 => {
                g.tick(12); g.set_hl(0xC6E9);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x484B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4829;
                if g.should_yield() { return; }
                continue;
            }
            0x4829 => {
                g.tick(12); g.set_hl(0x4A46);
                g.tick(16); g.push16(0x482F); g.pc = 0x4968; return;
            }
            0x482F => {
                g.tick(16); g.push16(0x4832); g.pc = 0x49E6; return;
            }
            0x4832 => {
                g.tick(8); g.a = 0x80;
                g.tick(12); g.write8(0xC976, g.a);
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xC977, g.a);
                g.tick(16); g.push16(0x483F); g.pc = 0x499F; return;
            }
            0x483F => {
                g.tick(16); g.push16(0x4842); g.pc = 0x47DF; return;
            }
            0x4842 => {
                g.tick(16); g.push16(0x4845); g.pc = 0x4949; return;
            }
            0x4845 => {
                g.tick(8); g.a = 0x02;
                g.tick(12); g.write8(0xCAE0, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x484B => {
                g.tick(8); g.a = 0x06;
                g.tick(12); g.write8(0xC6E8, g.a);
                g.tick(12); g.set_hl(0x4A4C);
                g.tick(16); g.push16(0x4856); g.pc = 0x4968; return;
            }
            0x4856 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC976, g.a);
                g.tick(12); g.write8(0xC977, g.a);
                g.tick(16); g.push16(0x4860); g.pc = 0x47DF; return;
            }
            0x4860 => {
                g.tick(16); g.push16(0x4863); g.pc = 0x4949; return;
            }
            0x4863 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4864 => {
                g.tick(16); g.push16(0x4867); g.pc = 0x4981; return;
            }
            0x4867 => {
                g.tick(12); g.set_hl(0x4A40);
                g.tick(16); g.push16(0x486D); g.pc = 0x4968; return;
            }
            0x486D => {
                g.tick(16); g.push16(0x4870); g.pc = 0x49CF; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3a_4870(g: &mut Gb) {
    loop {
        match g.pc {
            0x4870 => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xC976, g.a);
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xC977, g.a);
                g.tick(16); g.push16(0x487D); g.pc = 0x499F; return;
            }
            0x487D => {
                g.tick(16); g.push16(0x4880); g.pc = 0x47DF; return;
            }
            0x4880 => {
                g.tick(16); g.push16(0x4883); g.pc = 0x4949; return;
            }
            0x4883 => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCAE0, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4889 => {
                g.tick(16); g.push16(0x488C); g.pc = 0x4981; return;
            }
            0x488C => {
                g.tick(12); g.set_hl(0x4A3A);
                g.tick(16); g.push16(0x4892); g.pc = 0x4968; return;
            }
            0x4892 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC976, g.a);
                g.tick(12); g.write8(0xC977, g.a);
                g.tick(12); g.a = g.read8(0xCAF4);
                g.tick(12); g.write8(0xC6E9, g.a);
                g.tick(16); g.push16(0x48A2); g.pc = 0x47DF; return;
            }
            0x48A2 => {
                g.tick(16); g.push16(0x48A5); g.pc = 0x4949; return;
            }
            0x48A5 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x48A6 => {
                g.tick(12); g.set_hl(0xC973);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x06);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x48AE;
                if g.should_yield() { return; }
                continue;
            }
            0x48AE => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x48B3); g.pc = 0x47DF; return;
            }
            0x48B3 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x48B4 => {
                g.tick(12); g.set_hl(0xC973);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_cp(0x06);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x48BC;
                if g.should_yield() { return; }
                continue;
            }
            0x48BC => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC6E9);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                g.tick(16); g.push16(0x48C5); g.pc = 0x47E4; return;
            }
            0x48C5 => {
                g.tick(16); g.push16(0x48C8); g.pc = 0x47E4; return;
            }
            0x48C8 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x48C9 => {
                g.tick(12); g.a = g.read8(0xD49A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x48CE;
                if g.should_yield() { return; }
                continue;
            }
            0x48CE => {
                g.tick(12); g.a = g.read8(0xC970);
                g.tick(8); g.alu_cp(0xFF);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x48DC;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x48D5;
                if g.should_yield() { return; }
                continue;
            }
            0x48D5 => {
                g.tick(12); g.a = g.read8(0xC971);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x48F8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x48DC;
                if g.should_yield() { return; }
                continue;
            }
            0x48DC => {
                g.tick(12); g.a = g.read8(0xC970);
                g.tick(8); g.alu_cp(0x81);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x48F8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x48E3;
                if g.should_yield() { return; }
                continue;
            }
            0x48E3 => {
                g.tick(12); g.a = g.read8(0xC971);
                g.tick(8); g.alu_cp(0x00);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x48F8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x48EA;
                if g.should_yield() { return; }
                continue;
            }
            0x48EA => {
                g.tick(12); g.set_hl(0xD499);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x02; g.write8(g.hl(), v_t);
                g.tick(8); g.a = 0x05;
                g.tick(12); g.write8(0xC972, g.a);
                g.tick(16); g.push16(0x48F7); g.pc = 0x47DF; return;
            }
            0x48F7 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x48F8 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xC970, g.a);
                g.tick(12); g.write8(0xC971, g.a);
                g.tick(8); g.a = 0x0E;
                g.tick(12); g.write8(0xC6E8, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4906 => {
                g.tick(12); g.a = g.read8(0xD49A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x490B;
                if g.should_yield() { return; }
                continue;
            }
            0x490B => {
                g.tick(12); g.a = g.read8(0xC971);
                g.tick(8); g.alu_and(0xF0);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4921;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4912;
                if g.should_yield() { return; }
                continue;
            }
            0x4912 => {
                g.tick(12); g.a = g.read8(0xC971);
                g.tick(8); g.alu_and(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x491D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4919;
                if g.should_yield() { return; }
                continue;
            }
            0x4919 => {
                g.tick(16); g.push16(0x491C); g.pc = 0x47DF; return;
            }
            0x491C => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x491D => {
                g.tick(16); g.push16(0x4920); g.pc = 0x47E4; return;
            }
            0x4920 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4921 => {
                g.tick(8); g.a = 0x12;
                g.tick(12); g.write8(0xC6E8, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4927 => {
                g.tick(12); g.a = g.read8(0xD49A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x492C;
                if g.should_yield() { return; }
                continue;
            }
            0x492C => {
                g.tick(12); g.a = g.read8(0xC971);
                g.tick(8); g.alu_and(0xF3);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4932;
                if g.should_yield() { return; }
                continue;
            }
            0x4932 => {
                g.tick(16); g.push16(0x4935); g.pc = 0x47DF; return;
            }
            0x4935 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3a_4936(g: &mut Gb) {
    loop {
        match g.pc {
            0x4936 => {
                g.tick(16); g.push16(0x4939); g.pc = 0x47DF; return;
            }
            0x4939 => {
                g.tick(12); g.a = g.read8(0xD49A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x493E;
                if g.should_yield() { return; }
                continue;
            }
            0x493E => {
                g.tick(12); g.a = g.read8(0xC971);
                g.tick(8); g.alu_and(0xF0);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4944;
                if g.should_yield() { return; }
                continue;
            }
            0x4944 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC6E8, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4949 => {
                g.tick(12); g.a = g.read8(0xD49A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4949;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x494F;
                if g.should_yield() { return; }
                continue;
            }
            0x494F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC974, g.a);
                g.tick(12); g.write8(0xC975, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xD49A, g.a);
                g.tick(8); g.a = 0x88;
                g.tick(8); g.write8(0xFF01, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF02, g.a);
                g.tick(8); g.a = 0x81;
                g.tick(8); g.write8(0xFF02, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4968 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xC6EA, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xC6EB, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xC6EC, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xC6ED, g.a);
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xC6EE, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xC6EF, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4981 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_hl(0xC6EA);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC6EE);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xC976, g.a);
                g.tick(12); g.write8(0xC977, g.a);
                g.tick(12); g.set_hl(0xC6F0);
                g.tick(12); g.set_bc(0x0280);
                g.tick(16); g.push16(0x499E); g.pc = 0x4A2E; return;
            }
            0x499E => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x499F => {
                g.tick(12); g.set_hl(0x0000);
                g.tick(12); g.set_bc(0x0004);
                g.tick(12); g.set_de(0xC6EA);
                g.tick(16); g.push16(0x49AB); g.pc = 0x49C2; return;
            }
            0x49AB => {
                g.tick(12); g.a = g.read8(0xC976);
                g.tick(4); let v_t = g.a; g.c = v_t;
                g.tick(12); g.a = g.read8(0xC977);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.set_de(0xC6F0);
                g.tick(16); g.push16(0x49B9); g.pc = 0x49C2; return;
            }
            0x49B9 => {
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xC6EE, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xC6EF, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x49C2 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.l; g.alu_add(v_t);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x49C8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x49C7;
                if g.should_yield() { return; }
                continue;
            }
            0x49C7 => {
                g.tick(4); let v_r = g.alu_inc(g.h); g.h = v_r;
                g.pc = 0x49C8;
                if g.should_yield() { return; }
            }
            0x49C8 => {
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x49C2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x49CE;
                if g.should_yield() { return; }
                continue;
            }
            0x49CE => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x49CF => {
                g.tick(8); g.a = 0x01;
                g.tick(12); g.write8(0xC6F0, g.a);
                g.tick(12); g.a = g.read8(0xCAE2);
                g.tick(12); g.write8(0xC6F1, g.a);
                g.tick(8); g.a = 0xE4;
                g.tick(12); g.write8(0xC6F2, g.a);
                g.tick(12); g.a = g.read8(0xCAE3);
                g.tick(12); g.write8(0xC6F3, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x49E6 => {
                g.tick(12); g.a = g.read8(0xC6E9);
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(12); g.a = g.read8(0xCAF4);
                g.tick(4); let v_t = g.b; g.alu_sub(v_t);
                g.tick(12); g.set_hl(0xC978);
                g.tick(12); g.set_de(0x0028);
                g.pc = 0x49F4;
                if g.should_yield() { return; }
            }
            0x49F4 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x49FB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x49F7;
                if g.should_yield() { return; }
                continue;
            }
            0x49F7 => {
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(12);
                g.pc = 0x49F4;
                if g.should_yield() { return; }
                continue;
            }
            0x49FB => {
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(12); g.set_hl(0xC6F0);
                g.tick(8); g.c = 0x28;
                g.pc = 0x4A02;
                if g.should_yield() { return; }
            }
            0x4A02 => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.alu_and(0xF0);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(8); g.alu_and(0x08);
                g.tick(4); let v_t = g.d; g.a = v_t;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A1A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A16;
                if g.should_yield() { return; }
                continue;
            }
            0x4A16 => {
                g.tick(8); g.alu_or(0x90);
                g.tick(12);
                g.pc = 0x4A1C;
                if g.should_yield() { return; }
                continue;
            }
            0x4A1A => {
                g.tick(8); g.alu_or(0x80);
                g.pc = 0x4A1C;
                if g.should_yield() { return; }
            }
            0x4A1C => {
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.set_bc(0x3A01);
                g.tick(16); g.push16(0x4A23); g.pc = 0x15FE; return;
            }
            0x4A23 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_de(0x0010);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A02;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A2D;
                if g.should_yield() { return; }
                continue;
            }
            0x4A2D => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4A2E => {
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.pc = 0x4A30;
                if g.should_yield() { return; }
            }
            0x4A30 => {
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));
                g.tick(4); let v_t = g.c; g.a = v_t;
                g.tick(4); let v_t = g.b; g.alu_or(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A30;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A37;
                if g.should_yield() { return; }
                continue;
            }
            0x4A37 => {
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4A46 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4);
                g.tick(4); let v_t = g.b; g.alu_add(v_t);
                g.tick(4); g.write8(g.bc(), g.a);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4);
                g.tick(12); g.write8(0x0000, (g.sp & 0xFF) as u8); g.write8(0x0001, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(12); g.write8(0x0F00, (g.sp & 0xFF) as u8); g.write8(0x0F01, (g.sp >> 8) as u8);
                g.tick(4);
                g.tick(4);
                g.tick(4);
                g.tick(4); g.op_rrca();
                g.tick(4);
                g.pc = 0x4A5E;
                if g.should_yield() { return; }
            }
            0x4A5E => {
                g.tick(12); g.a = g.read8(0xD49A);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0x4A6D);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); g.pc = g.hl(); return;
            }
            0x4AAD => {
                g.tick(12); g.set_hl(0xD49A);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4AB2 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4AB3 => {
                g.tick(8); g.a = 0x33;
                g.tick(16); g.push16(0x4AB8); g.pc = 0x4B5F; return;
            }
            0x4AB8 => {
                g.tick(16); g.push16(0x4ABB); g.pc = 0x4AAD; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3a_4abb(g: &mut Gb) {
    loop {
        match g.pc {
            0x4ABB => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4ABC => {
                g.tick(12); g.a = g.read8(0xC6EA);
                g.tick(16); g.push16(0x4AC2); g.pc = 0x4B5F; return;
            }
            0x4AC2 => {
                g.tick(16); g.push16(0x4AC5); g.pc = 0x4AAD; return;
            }
            0x4AC5 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4AC6 => {
                g.tick(12); g.a = g.read8(0xC6EB);
                g.tick(16); g.push16(0x4ACC); g.pc = 0x4B5F; return;
            }
            0x4ACC => {
                g.tick(16); g.push16(0x4ACF); g.pc = 0x4AAD; return;
            }
            0x4ACF => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4AD0 => {
                g.tick(12); g.a = g.read8(0xC6EC);
                g.tick(16); g.push16(0x4AD6); g.pc = 0x4B5F; return;
            }
            0x4AD6 => {
                g.tick(16); g.push16(0x4AD9); g.pc = 0x4AAD; return;
            }
            0x4AD9 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4ADA => {
                g.tick(12); g.a = g.read8(0xC6ED);
                g.tick(16); g.push16(0x4AE0); g.pc = 0x4B5F; return;
            }
            0x4AE0 => {
                g.tick(16); g.push16(0x4AE3); g.pc = 0x4AAD; return;
            }
            0x4AE3 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4AE4 => {
                g.tick(12); g.set_hl(0xC976);
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_or(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4B0C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4AEE;
                if g.should_yield() { return; }
                continue;
            }
            0x4AEE => {
                g.tick(8); g.set_de(g.de().wrapping_sub(1));
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(12); g.a = g.read8(0xC974);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xC975);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.set_hl(0xC6F0);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_t = g.e; g.a = v_t;
                g.tick(12); g.write8(0xC974, g.a);
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(12); g.write8(0xC975, g.a);
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(16); g.push16(0x4B0B); g.pc = 0x4B5F; return;
            }
            0x4B0B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4B0C => {
                g.tick(16); g.push16(0x4B0F); g.pc = 0x4AAD; return;
            }
            0x4B0F => {
                g.tick(12); g.a = g.read8(0xC6EE);
                g.tick(16); g.push16(0x4B15); g.pc = 0x4B5F; return;
            }
            0x4B15 => {
                g.tick(16); g.push16(0x4B18); g.pc = 0x4AAD; return;
            }
            0x4B18 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4B19 => {
                g.tick(12); g.a = g.read8(0xC6EF);
                g.tick(16); g.push16(0x4B1F); g.pc = 0x4B5F; return;
            }
            0x4B1F => {
                g.tick(16); g.push16(0x4B22); g.pc = 0x4AAD; return;
            }
            0x4B22 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4B23 => {
                g.tick(8); g.a = 0x00;
                g.tick(16); g.push16(0x4B28); g.pc = 0x4B5F; return;
            }
            0x4B28 => {
                g.tick(16); g.push16(0x4B2B); g.pc = 0x4AAD; return;
            }
            0x4B2B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4B2C => {
                g.tick(8); g.a = g.read8(0xFF01);
                g.tick(12); g.write8(0xC970, g.a);
                g.tick(8); g.a = 0x00;
                g.tick(16); g.push16(0x4B36); g.pc = 0x4B5F; return;
            }
            0x4B36 => {
                g.tick(16); g.push16(0x4B39); g.pc = 0x4AAD; return;
            }
            0x4B39 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4B3A => {
                g.tick(8); g.a = g.read8(0xFF01);
                g.tick(12); g.write8(0xC971, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD49A, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4B44 => {
                g.tick(8); g.a = 0x0F;
                g.tick(16); g.push16(0x4B49); g.pc = 0x4B5F; return;
            }
            0x4B49 => {
                g.tick(16); g.push16(0x4B4C); g.pc = 0x4AAD; return;
            }
            0x4B4C => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4B4D => {
                g.tick(8); g.a = 0x00;
                g.tick(16); g.push16(0x4B52); g.pc = 0x4B5F; return;
            }
            0x4B52 => {
                g.tick(16); g.push16(0x4B55); g.pc = 0x4AAD; return;
            }
            0x4B55 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3a_4b56(g: &mut Gb) {
    loop {
        match g.pc {
            0x4B56 => {
                g.tick(8); g.a = 0x08;
                g.tick(16); g.push16(0x4B5B); g.pc = 0x4B5F; return;
            }
            0x4B5B => {
                g.tick(16); g.push16(0x4B5E); g.pc = 0x4AAD; return;
            }
            0x4B5E => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4B5F => {
                g.tick(8); g.write8(0xFF01, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF02, g.a);
                g.tick(8); g.a = 0x81;
                g.tick(8); g.write8(0xFF02, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4B6A => {
                g.tick(8); g.a = g.read8(0xFF01);
                g.tick(12); g.write8(0xC971, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD49A, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4B74 => {
                g.tick(12); g.a = g.read8(0xCFCA);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(8); g.write8(0xFFDB, g.a);
                g.tick(16); g.push16(0x4B81); g.pc = 0x4F24; return;
            }
            0x4B81 => {
                g.tick(8); g.a = g.read8(0xFFFF);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF0F, g.a);
                g.tick(8); g.a = 0x09;
                g.tick(8); g.write8(0xFFFF, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x4B91); g.pc = 0x4C30; return;
            }
            0x4B91 => {
                g.tick(16); g.push16(0x4B94); g.pc = 0x4785; return;
            }
            0x4B94 => {
                g.tick(12); g.a = g.read8(0xCAF9);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4B9E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B9A;
                if g.should_yield() { return; }
                continue;
            }
            0x4B9A => {
                g.tick(8); g.a = 0x10;
                g.tick(12);
                g.pc = 0x4BA0;
                if g.should_yield() { return; }
                continue;
            }
            0x4B9E => {
                g.tick(8); g.a = 0x13;
                g.pc = 0x4BA0;
                if g.should_yield() { return; }
            }
            0x4BA0 => {
                g.tick(12); g.write8(0xCAE2, g.a);
                g.tick(16); g.push16(0x4BA6); g.pc = 0x4EFC; return;
            }
            0x4BA6 => {
                g.tick(16); g.push16(0x4BA9); g.pc = 0x16DD; return;
            }
            0x4BA9 => {
                g.tick(12); g.set_hl(0x41C2);
                g.tick(8); g.b = 0x10;
                g.tick(16); g.push16(0x4BB1); g.pc = 0x3E84; return;
            }
            0x4BB1 => {
                g.tick(12); g.set_hl(0x427C);
                g.tick(8); g.b = 0x10;
                g.tick(16); g.push16(0x4BB9); g.pc = 0x3E84; return;
            }
            0x4BB9 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x4BC0); g.pc = 0x4C0C; return;
            }
            0x4BC0 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4BF4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4BC2;
                if g.should_yield() { return; }
                continue;
            }
            0x4BC2 => {
                g.tick(12); g.a = g.read8(0xCAF9);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4BF4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4BC8;
                if g.should_yield() { return; }
                continue;
            }
            0x4BC8 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD499, g.a);
                g.tick(12); g.write8(0xD49A, g.a);
                g.tick(8); g.c = 0x0C;
                g.tick(16); g.push16(0x4BD4); g.pc = 0x372F; return;
            }
            0x4BD4 => {
                g.tick(16); g.push16(0x4BD7); g.pc = 0x370F; return;
            }
            0x4BD7 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x4BDD); g.pc = 0x4C50; return;
            }
            0x4BDD => {
                g.tick(8); g.a = 0x07;
                g.tick(16); g.push16(0x4BE2); g.pc = 0x4785; return;
            }
            0x4BE2 => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCAE2, g.a);
                g.tick(16); g.push16(0x4BEA); g.pc = 0x4EFC; return;
            }
            0x4BEA => {
                g.tick(16); g.push16(0x4BED); g.pc = 0x371B; return;
            }
            0x4BED => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x4BF4); g.pc = 0x4C0C; return;
            }
            0x4BF4 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD499, g.a);
                g.tick(12); g.write8(0xD49A, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF0F, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFFFF, g.a);
                g.tick(16); g.push16(0x4C04); g.pc = 0x0F3D; return;
            }
            0x4C04 => {
                g.tick(16); g.push16(0x4C07); g.pc = 0x4F3B; return;
            }
            0x4C07 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(12); g.write8(0xCFCA, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C0C => {
                g.tick(16); g.push16(0x4C0F); g.pc = 0x4F16; return;
            }
            0x4C0F => {
                g.tick(16); g.push16(0x4C12); g.pc = 0x381E; return;
            }
            0x4C12 => {
                g.tick(16); g.push16(0x4C15); g.pc = 0x4ECA; return;
            }
            0x4C15 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4C2E;
                    return;
                }
                g.tick(8);
                g.pc = 0x4C17;
                if g.should_yield() { return; }
                continue;
            }
            0x4C17 => {
                g.tick(12); g.a = g.read8(0xC6E8);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4C2C;
                    return;
                }
                g.tick(8);
                g.pc = 0x4C1E;
                if g.should_yield() { return; }
                continue;
            }
            0x4C1E => {
                g.tick(16); g.push16(0x4C21); g.pc = 0x47A8; return;
            }
            0x4C21 => {
                g.tick(16); g.push16(0x4C24); g.pc = 0x4F51; return;
            }
            0x4C24 => {
                g.tick(16); g.push16(0x4C27); g.pc = 0x4F82; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3a_4c27(g: &mut Gb) {
    loop {
        match g.pc {
            0x4C27 => {
                g.tick(16); g.push16(0x4C2A); g.pc = 0x1E64; return;
            }
            0x4C2A => {
                g.tick(12);
                g.pc = 0x4C0F;
                return;
            }
            0x4C2C => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C2E => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C30 => {
                g.tick(12); g.set_hl(0x439C);
                g.tick(8); g.b = 0x10;
                g.tick(16); g.push16(0x4C38); g.pc = 0x3E84; return;
            }
            0x4C38 => {
                g.tick(4); let v_t = g.l; g.a = v_t;
                g.tick(12); g.write8(0xCAF5, g.a);
                g.tick(4); let v_t = g.h; g.a = v_t;
                g.tick(12); g.write8(0xCAF6, g.a);
                g.tick(8); g.a = 0x00;
                g.tick(4); g.op_rla();
                g.tick(12); g.write8(0xCAF9, g.a);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4C4D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4C49;
                if g.should_yield() { return; }
                continue;
            }
            0x4C49 => {
                g.tick(8); g.a = 0x05;
                g.tick(12);
                g.pc = 0x4C4F;
                if g.should_yield() { return; }
                continue;
            }
            0x4C4D => {
                g.tick(8); g.a = 0x09;
                g.pc = 0x4C4F;
                if g.should_yield() { return; }
            }
            0x4C4F => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4C50 => {
                g.tick(16); g.push16(0x4C53); g.pc = 0x16DD; return;
            }
            0x4C53 => {
                g.tick(12); g.set_hl(0x44BC);
                g.tick(8); g.b = 0x10;
                g.tick(16); g.push16(0x4C5B); g.pc = 0x3E84; return;
            }
            0x4C5B => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4CB1 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFDB, g.a);
                g.tick(16); g.push16(0x4CB7); g.pc = 0x4F24; return;
            }
            0x4CB7 => {
                g.tick(16); g.push16(0x4CBA); g.pc = 0x5A08; return;
            }
            0x4CBA => {
                g.tick(8); g.a = g.read8(0xFFFF);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF0F, g.a);
                g.tick(8); g.a = 0x09;
                g.tick(8); g.write8(0xFFFF, g.a);
                g.tick(16); g.push16(0x4CC7); g.pc = 0x4783; return;
            }
            0x4CC7 => {
                g.tick(8); g.a = 0x10;
                g.tick(12); g.write8(0xCAE2, g.a);
                g.tick(16); g.push16(0x4CCF); g.pc = 0x4EFC; return;
            }
            0x4CCF => {
                g.tick(16); g.push16(0x4CD2); g.pc = 0x4D11; return;
            }
            0x4CD2 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4CFA;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4CD4;
                if g.should_yield() { return; }
                continue;
            }
            0x4CD4 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD499, g.a);
                g.tick(12); g.write8(0xD49A, g.a);
                g.tick(8); g.c = 0x0C;
                g.tick(16); g.push16(0x4CE0); g.pc = 0x372F; return;
            }
            0x4CE0 => {
                g.tick(16); g.push16(0x4CE3); g.pc = 0x370F; return;
            }
            0x4CE3 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(16); g.push16(0x4CE9); g.pc = 0x5AD3; return;
            }
            0x4CE9 => {
                g.tick(16); g.push16(0x4CEC); g.pc = 0x4783; return;
            }
            0x4CEC => {
                g.tick(8); g.a = 0x03;
                g.tick(12); g.write8(0xCAE2, g.a);
                g.tick(16); g.push16(0x4CF4); g.pc = 0x4EFC; return;
            }
            0x4CF4 => {
                g.tick(16); g.push16(0x4CF7); g.pc = 0x371B; return;
            }
            0x4CF7 => {
                g.tick(16); g.push16(0x4CFA); g.pc = 0x4D11; return;
            }
            0x4CFA => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD499, g.a);
                g.tick(12); g.write8(0xD49A, g.a);
                g.tick(16); g.push16(0x4D04); g.pc = 0x4F09; return;
            }
            0x4D04 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF0F, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFFFF, g.a);
                g.tick(16); g.push16(0x4D0D); g.pc = 0x0F3D; return;
            }
            0x4D0D => {
                g.tick(16); g.push16(0x4D10); g.pc = 0x4F3B; return;
            }
            0x4D10 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4D11 => {
                g.tick(16); g.push16(0x4D14); g.pc = 0x4F16; return;
            }
            0x4D14 => {
                g.tick(16); g.push16(0x4D17); g.pc = 0x381E; return;
            }
            0x4D17 => {
                g.tick(16); g.push16(0x4D1A); g.pc = 0x4ECA; return;
            }
            0x4D1A => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4D33;
                    return;
                }
                g.tick(8);
                g.pc = 0x4D1C;
                if g.should_yield() { return; }
                continue;
            }
            0x4D1C => {
                g.tick(12); g.a = g.read8(0xC6E8);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4D31;
                    return;
                }
                g.tick(8);
                g.pc = 0x4D23;
                if g.should_yield() { return; }
                continue;
            }
            0x4D23 => {
                g.tick(16); g.push16(0x4D26); g.pc = 0x47A8; return;
            }
            0x4D26 => {
                g.tick(16); g.push16(0x4D29); g.pc = 0x4F51; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3a_4d29(g: &mut Gb) {
    loop {
        match g.pc {
            0x4D29 => {
                g.tick(16); g.push16(0x4D2C); g.pc = 0x4F82; return;
            }
            0x4D2C => {
                g.tick(16); g.push16(0x4D2F); g.pc = 0x1E64; return;
            }
            0x4D2F => {
                g.tick(12);
                g.pc = 0x4D14;
                return;
            }
            0x4D31 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4D33 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4E24 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFDB, g.a);
                g.tick(16); g.push16(0x4E2A); g.pc = 0x4F24; return;
            }
            0x4E2A => {
                g.tick(16); g.push16(0x4E2D); g.pc = 0x63EA; return;
            }
            0x4E2D => {
                g.tick(8); g.a = g.read8(0xFFFF);
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF0F, g.a);
                g.tick(8); g.a = 0x09;
                g.tick(8); g.write8(0xFFFF, g.a);
                g.tick(16); g.push16(0x4E3A); g.pc = 0x4783; return;
            }
            0x4E3A => {
                g.tick(8); g.a = 0x13;
                g.tick(12); g.write8(0xCAE2, g.a);
                g.tick(16); g.push16(0x4E42); g.pc = 0x4EFC; return;
            }
            0x4E42 => {
                g.tick(16); g.push16(0x4E45); g.pc = 0x4F16; return;
            }
            0x4E45 => {
                g.tick(16); g.push16(0x4E48); g.pc = 0x381E; return;
            }
            0x4E48 => {
                g.tick(16); g.push16(0x4E4B); g.pc = 0x4ECA; return;
            }
            0x4E4B => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4E62;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E4D;
                if g.should_yield() { return; }
                continue;
            }
            0x4E4D => {
                g.tick(12); g.a = g.read8(0xC6E8);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4E62;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4E54;
                if g.should_yield() { return; }
                continue;
            }
            0x4E54 => {
                g.tick(16); g.push16(0x4E57); g.pc = 0x47A8; return;
            }
            0x4E57 => {
                g.tick(16); g.push16(0x4E5A); g.pc = 0x4F51; return;
            }
            0x4E5A => {
                g.tick(16); g.push16(0x4E5D); g.pc = 0x4F82; return;
            }
            0x4E5D => {
                g.tick(16); g.push16(0x4E60); g.pc = 0x1E64; return;
            }
            0x4E60 => {
                g.tick(12);
                g.pc = 0x4E45;
                if g.should_yield() { return; }
                continue;
            }
            0x4E62 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD499, g.a);
                g.tick(12); g.write8(0xD49A, g.a);
                g.tick(16); g.push16(0x4E6C); g.pc = 0x4F09; return;
            }
            0x4E6C => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFF0F, g.a);
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(8); g.write8(0xFFFF, g.a);
                g.tick(16); g.push16(0x4E75); g.pc = 0x0F3D; return;
            }
            0x4E75 => {
                g.tick(16); g.push16(0x4E78); g.pc = 0x4F3B; return;
            }
            0x4E78 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4ECA => {
                g.tick(8); g.a = g.read8(0xFFB4);
                g.tick(8); g.alu_and(0x02);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4ED2;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4ED0;
                if g.should_yield() { return; }
                continue;
            }
            0x4ED0 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4ED2 => {
                g.tick(12); g.a = g.read8(0xC6E8);
                g.tick(8); g.alu_cp(0x0C);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4EF6;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4ED9;
                if g.should_yield() { return; }
                continue;
            }
            0x4ED9 => {
                g.tick(12); g.a = g.read8(0xD49A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4ED9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4EDF;
                if g.should_yield() { return; }
                continue;
            }
            0x4EDF => {
                g.tick(8); g.a = 0x16;
                g.tick(12); g.write8(0xD49A, g.a);
                g.tick(8); g.a = 0x88;
                g.tick(8); g.write8(0xFF01, g.a);
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFF02, g.a);
                g.tick(8); g.a = 0x81;
                g.tick(8); g.write8(0xFF02, g.a);
                g.pc = 0x4EF0;
                if g.should_yield() { return; }
            }
            0x4EF0 => {
                g.tick(12); g.a = g.read8(0xD49A);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4EF0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4EF6;
                if g.should_yield() { return; }
                continue;
            }
            0x4EF6 => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFDB, g.a);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4EFC => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(12); g.set_de(0xC978);
                g.tick(12); g.set_bc(0x0168);
                g.tick(16); g.push16(0x4F08); g.pc = 0x00B1; return;
            }
            0x4F08 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F09 => {
                g.tick(12); g.set_hl(0xC978);
                g.tick(12); g.set_de(0xC3A0);
                g.tick(12); g.set_bc(0x0168);
                g.tick(16); g.push16(0x4F15); g.pc = 0x00B1; return;
            }
            0x4F15 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F16 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFB1, g.a);
                g.tick(8); g.write8(0xFFB2, g.a);
                g.tick(8); g.write8(0xFFB3, g.a);
                g.tick(8); g.write8(0xFFB4, g.a);
                g.tick(8); g.write8(0xFFB5, g.a);
                g.tick(8); g.write8(0xFFB6, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F24 => {
                g.tick(16); g.push16(0x4F27); g.pc = 0x4F42; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3a_4f27(g: &mut Gb) {
    loop {
        match g.pc {
            0x4F27 => {
                g.tick(12); g.a = g.read8(0xC0EF);
                g.tick(12); g.write8(0xC0F0, g.a);
                g.tick(8); g.a = 0x20;
                g.tick(12); g.write8(0xC0EF, g.a);
                g.tick(8); g.a = 0xA3;
                g.tick(12); g.write8(0xC0EE, g.a);
                g.tick(16); g.push16(0x4F3A); g.pc = 0x2238; return;
            }
            0x4F3A => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F3B => {
                g.tick(16); g.push16(0x4F3E); g.pc = 0x4F42; return;
            }
            0x4F3E => {
                g.tick(16); g.push16(0x4F41); g.pc = 0x216B; return;
            }
            0x4F41 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F42 => {
                g.tick(8); g.a = 0x04;
                g.tick(12); g.write8(0xCFC6, g.a);
                g.tick(16); g.push16(0x4F4A); g.pc = 0x2233; return;
            }
            0x4F4A => {
                g.tick(12); g.a = g.read8(0xCFC6);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F4A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F50;
                if g.should_yield() { return; }
                continue;
            }
            0x4F50 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F51 => {
                g.tick(12); g.a = g.read8(0xC970);
                g.tick(8); g.alu_cp(0x81);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F62;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F58;
                if g.should_yield() { return; }
                continue;
            }
            0x4F58 => {
                g.tick(12); g.a = g.read8(0xC971);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F7C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F5F;
                if g.should_yield() { return; }
                continue;
            }
            0x4F5F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12);
                g.pc = 0x4F7E;
                if g.should_yield() { return; }
                continue;
            }
            0x4F62 => {
                g.tick(12); g.a = g.read8(0xC971);
                g.tick(8); g.alu_and(0xE0);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4F68;
                if g.should_yield() { return; }
                continue;
            }
            0x4F68 => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F78;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F6C;
                if g.should_yield() { return; }
                continue;
            }
            0x4F6C => {
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4F74;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4F70;
                if g.should_yield() { return; }
                continue;
            }
            0x4F70 => {
                g.tick(8); g.a = 0x06;
                g.tick(12);
                g.pc = 0x4F7E;
                if g.should_yield() { return; }
                continue;
            }
            0x4F74 => {
                g.tick(8); g.a = 0x07;
                g.tick(12);
                g.pc = 0x4F7E;
                if g.should_yield() { return; }
                continue;
            }
            0x4F78 => {
                g.tick(8); g.a = 0x04;
                g.tick(12);
                g.pc = 0x4F7E;
                if g.should_yield() { return; }
                continue;
            }
            0x4F7C => {
                g.tick(8); g.a = 0x05;
                g.pc = 0x4F7E;
                if g.should_yield() { return; }
            }
            0x4F7E => {
                g.tick(12); g.write8(0xCAE0, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4F82 => {
                g.tick(12); g.a = g.read8(0xCAE0);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4F87;
                if g.should_yield() { return; }
                continue;
            }
            0x4F87 => {
                g.tick(8); g.push16(g.af());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(12); g.set_hl(0xC404);
                g.tick(12); g.set_bc(0x0A12);
                g.tick(16); g.push16(0x4F94); g.pc = 0x16F0; return;
            }
            0x4F94 => {
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0x4FCA);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(12); g.set_hl(0xC42D);
                g.tick(16); g.push16(0x4FA6); g.pc = 0x1723; return;
            }
            0x4FA6 => {
                g.tick(12); g.set_hl(0xC4CE);
                g.tick(12); g.set_de(0x4FB8);
                g.tick(16); g.push16(0x4FAF); g.pc = 0x1723; return;
            }
            0x4FAF => {
                g.tick(8); g.a = 0x01;
                g.tick(8); g.write8(0xFFBA, g.a);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xCAE0, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x525D => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.pc = 0x525F;
                if g.should_yield() { return; }
            }
            0x525F => {
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_r = g.alu_dec(g.c); g.c = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x525F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x5265;
                if g.should_yield() { return; }
                continue;
            }
            0x5265 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(12); g.set_bc(0x0014);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_r = g.alu_dec(g.b); g.b = v_r;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x525D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x526E;
                if g.should_yield() { return; }
                continue;
            }
            0x526E => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x5A08 => {
                g.tick(16); g.push16(0x5A0B); g.pc = 0x3DD8; return;
            }
            0x5A0B => {
                g.tick(16); g.push16(0x5A0E); g.pc = 0x16DD; return;
            }
            0x5A0E => {
                g.tick(12); g.set_de(0x5BFA);
                g.tick(12); g.set_hl(0x9000);
                g.tick(12); g.set_bc(0x3A7F);
                g.tick(16); g.push16(0x5A1A); g.pc = 0x15FE; return;
            }
            0x5A1A => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(16); g.push16(0x5A20); g.pc = 0x5BDF; return;
            }
            0x5A20 => {
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(16); g.push16(0x5A26); g.pc = 0x5BEB; return;
            }
            0x5A26 => {
                g.tick(12); g.set_hl(0xC3B3);
                g.tick(16); g.push16(0x5A2C); g.pc = 0x5BEB; return;
            }
            0x5A2C => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.set_hl(0xC3A0);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0xC3B3);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_de(0x5A73);
                g.tick(12); g.set_hl(0xC3CD);
                g.tick(16); g.push16(0x5A3F); g.pc = 0x1723; return;
            }
            0x5A3F => {
                g.tick(12); g.set_de(0x5A7D);
                g.tick(12); g.set_hl(0xC3F3);
                g.tick(16); g.push16(0x5A48); g.pc = 0x1723; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

