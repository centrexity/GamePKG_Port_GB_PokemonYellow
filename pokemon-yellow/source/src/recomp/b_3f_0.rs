// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x3F (part 0).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::gb::Gb;

pub fn f_3f_429f(g: &mut Gb) {
    loop {
        match g.pc {
            0x429F => {
                g.tick(4); let v_t = g.e; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_adc(v_t);
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.l = v_t;
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.l; g.h = v_t;
                g.tick(4); let v_t = g.b; g.c = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.d; g.e = v_t;
                g.tick(8);
                let v_t = g.b; g.cb_bit(1, v_t);
                g.tick(4); g.do_stop(); g.pc = 0x42AC; return;
            }
            0x42AC => {
                g.tick(12); let v_w = g.alu_add_sp(0x53); g.set_hl(v_w);
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.h; g.alu_and(v_t);
                g.tick(4);
                g.tick(8); g.alu_sbc(0x53);
                g.tick(4); let v_t = g.a; g.alu_cp(v_t);
                g.tick(4);
                g.tick(4); let v_t = g.b; g.d = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x42B9;
                if g.should_yield() { return; }
                continue;
            }
            0x42B9 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
                g.tick(8); g.push16(g.de());
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.a; g.alu_or(v_t);
                g.tick(4); let v_t = g.b; g.e = v_t;
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.tick(4); let v_t = g.b; g.l = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.b; g.h = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.c; g.e = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.d; g.h = v_t;
                g.tick(4); let v_r = g.alu_dec(g.l); g.l = v_r;
                g.tick(4);
                g.tick(12); g.sp = 0xA05F;
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(4); let v_t = g.l; g.d = v_t;
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.a; g.alu_or(v_t);
                g.tick(4); let v_t = g.d; g.b = v_t;
                g.tick(8); g.ime = true; g.ime_delay = 0; g.pc = g.pop16(); return;
            }
            0x430A => {
                g.tick(4); let v_t = g.e; g.b = v_t;
                g.tick(4);
                g.tick(4); let v_t = g.h; g.alu_sbc(v_t);
                g.tick(4); let v_t = g.a; g.b = v_t;
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4354;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4310;
                if g.should_yield() { return; }
                continue;
            }
            0x4310 => {
                g.tick(8); g.push16(0x4311); g.pc = 0x0020; return;
            }
            0x4311 => {
                g.tick(4); let v_t = g.h; g.b = v_t;
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.b = v_t;
                g.tick(8); g.ime = true; g.ime_delay = 0; g.pc = g.pop16(); return;
            }
            0x4354 => {
                g.tick(4); let v_t = g.a; g.b = v_t;
                g.tick(4); let v_t = g.h; g.c = v_t;
                g.tick(8); g.push16(0x4357); g.pc = 0x0030; return;
            }
            0x4357 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.c = v_t;
                g.pc = 0x4358;
                return;
            }
            0x448B => {
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(8); g.b = 0x1D;
                g.tick(4); g.op_rla();
                g.tick(4); g.op_rla();
                g.tick(4); g.op_rla();
                g.tick(4); g.op_rlca();
                g.tick(4); g.op_rla();
                g.tick(4); g.op_rla();
                g.tick(4); g.op_rla();
                g.tick(4); g.op_rlca();
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); g.op_rlca();
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(12); g.set_de(0x1407);
                g.tick(4); g.write8(g.de(), g.a);
                g.tick(8); g.b = 0x18;
                g.tick(12); g.set_de(0x1111);
                g.tick(12); g.set_de(0x1111);
                g.tick(12); g.set_bc(0x0101);
                g.tick(8); g.d = 0x16;
                g.tick(8); g.b = 0x06;
                g.tick(8); g.b = 0x14;
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(12); g.set_de(0x1211);
                g.tick(12); g.set_de(0x1211);
                g.tick(12); g.set_de(0x1111);
                g.tick(12); g.set_de(0x1D11);
                g.tick(4); g.op_rlca();
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(12); g.set_bc(0x1711);
                g.tick(8); g.d = 0x18;
                g.tick(12); g.set_de(0x1111);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.set_de(0x1111);
                g.tick(12); g.set_de(0x1D1D);
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.pc = 0x44DD;
                if g.should_yield() { return; }
            }
            0x44DD => {
                g.tick(12); g.a = g.read8(0xD42F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(5, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x44F8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x44E4;
                if g.should_yield() { return; }
                continue;
            }
            0x44E4 => {
                g.tick(12); g.a = g.read8(0xD42F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x44F8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x44EB;
                if g.should_yield() { return; }
                continue;
            }
            0x44EB => {
                g.tick(16); g.push16(0x44EE); g.pc = 0x4DB8; return;
            }
            0x44EE => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x44F8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x44F0;
                if g.should_yield() { return; }
                continue;
            }
            0x44F0 => {
                g.tick(12); g.a = g.read8(0xD6FF);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x44F8;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x44F6;
                if g.should_yield() { return; }
                continue;
            }
            0x44F6 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x44F8 => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x44FA => {
                g.tick(12); g.set_hl(0xD42F);
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(4, v_t);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xEF; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4515;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4503;
                if g.should_yield() { return; }
                continue;
            }
            0x4503 => {
                g.tick(16); g.push16(0x4506); g.pc = 0x1542; return;
            }
            0x4506 => {
                g.tick(16); g.push16(0x4509); g.pc = 0x4523; return;
            }
            0x4509 => {
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xC1F2, g.a);
                g.tick(16); g.push16(0x4511); g.pc = 0x4B84; return;
            }
            0x4511 => {
                g.tick(16); g.push16(0x4514); g.pc = 0x45BC; return;
            }
            0x4514 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4515 => {
                g.tick(16); g.push16(0x4518); g.pc = 0x453F; return;
            }
            0x4518 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD430, g.a);
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(12); g.write8(0xC1F9, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4523 => {
                g.tick(12); g.set_hl(0xC1F0);
                g.tick(16); g.push16(0x4529); g.pc = 0x452C; return;
            }
            0x4529 => {
                g.tick(12); g.set_hl(0xC2F0);
                g.pc = 0x452C;
                if g.should_yield() { return; }
            }
            0x452C => {
                g.tick(12); g.set_bc(0x0010);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x4533); g.pc = 0x166E; return;
            }
            0x4533 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4534 => {
                g.tick(16); g.push16(0x4537); g.pc = 0x453F; return;
            }
            0x4537 => {
                g.tick(16); g.push16(0x453A); g.pc = 0x45BC; return;
            }
            0x453A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD430, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x453F => {
                g.tick(12); g.set_bc(0xC1F0);
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xD430);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x45AA;
                    return;
                }
                g.tick(8);
                g.pc = 0x4554;
                if g.should_yield() { return; }
                continue;
            }
            0x4554 => {
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x459E;
                    return;
                }
                g.tick(8);
                g.pc = 0x4558;
                if g.should_yield() { return; }
                continue;
            }
            0x4558 => {
                g.tick(8); g.alu_cp(0x02);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4584;
                    return;
                }
                g.tick(8);
                g.pc = 0x455C;
                if g.should_yield() { return; }
                continue;
            }
            0x455C => {
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x45AA;
                    return;
                }
                g.tick(8);
                g.pc = 0x4560;
                if g.should_yield() { return; }
                continue;
            }
            0x4560 => {
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x45A4;
                    return;
                }
                g.tick(8);
                g.pc = 0x4564;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3f_4564(g: &mut Gb) {
    loop {
        match g.pc {
            0x4564 => {
                g.tick(8); g.alu_cp(0x05);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x45A7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4568;
                if g.should_yield() { return; }
                continue;
            }
            0x4568 => {
                g.tick(8); g.alu_cp(0x06);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x45A1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x456C;
                if g.should_yield() { return; }
                continue;
            }
            0x456C => {
                g.tick(8); g.alu_cp(0x07);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4572;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4570;
                if g.should_yield() { return; }
                continue;
            }
            0x4570 => {
                g.tick(12);
                g.pc = 0x459E;
                if g.should_yield() { return; }
                continue;
            }
            0x4572 => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x45A4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4578;
                if g.should_yield() { return; }
                continue;
            }
            0x4578 => {
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x45A7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x457C;
                if g.should_yield() { return; }
                continue;
            }
            0x457C => {
                g.tick(8); g.alu_cp(0x08);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x45A1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4580;
                if g.should_yield() { return; }
                continue;
            }
            0x4580 => {
                g.tick(8); g.alu_cp(0x0C);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x459E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4584;
                if g.should_yield() { return; }
                continue;
            }
            0x4584 => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x458D;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x458A;
                if g.should_yield() { return; }
                continue;
            }
            0x458A => {
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(12);
                g.pc = 0x45AA;
                if g.should_yield() { return; }
                continue;
            }
            0x458D => {
                g.tick(8); g.alu_cp(0x04);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4594;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4591;
                if g.should_yield() { return; }
                continue;
            }
            0x4591 => {
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(12);
                g.pc = 0x45AA;
                if g.should_yield() { return; }
                continue;
            }
            0x4594 => {
                g.tick(8); g.alu_cp(0x08);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x459B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4598;
                if g.should_yield() { return; }
                continue;
            }
            0x4598 => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(12);
                g.pc = 0x45AA;
                if g.should_yield() { return; }
                continue;
            }
            0x459B => {
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(12);
                g.pc = 0x45AA;
                if g.should_yield() { return; }
                continue;
            }
            0x459E => {
                g.tick(4); let v_r = g.alu_inc(g.d); g.d = v_r;
                g.tick(12);
                g.pc = 0x45AA;
                if g.should_yield() { return; }
                continue;
            }
            0x45A1 => {
                g.tick(4); let v_r = g.alu_dec(g.d); g.d = v_r;
                g.tick(12);
                g.pc = 0x45AA;
                if g.should_yield() { return; }
                continue;
            }
            0x45A4 => {
                g.tick(4); let v_r = g.alu_inc(g.e); g.e = v_r;
                g.tick(12);
                g.pc = 0x45AA;
                if g.should_yield() { return; }
                continue;
            }
            0x45A7 => {
                g.tick(4); let v_r = g.alu_dec(g.e); g.e = v_r;
                g.tick(12);
                g.pc = 0x45AA;
                if g.should_yield() { return; }
                continue;
            }
            0x45AA => {
                g.tick(12); g.set_hl(0x0104);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.write8(g.hl(), 0xFE);
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD471);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x20; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x45BC => {
                g.tick(8); g.a = 0x49;
                g.tick(12); g.write8(0xC1F0, g.a);
                g.tick(8); g.a = 0xFF;
                g.tick(12); g.write8(0xC1F2, g.a);
                g.tick(12); g.a = g.read8(0xD430);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x45E4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x45CC;
                if g.should_yield() { return; }
                continue;
            }
            0x45CC => {
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x45E4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x45D0;
                if g.should_yield() { return; }
                continue;
            }
            0x45D0 => {
                g.tick(8); g.alu_cp(0x03);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x45EB;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x45D4;
                if g.should_yield() { return; }
                continue;
            }
            0x45D4 => {
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x45E4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x45D8;
                if g.should_yield() { return; }
                continue;
            }
            0x45D8 => {
                g.tick(8); g.alu_cp(0x06);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x45E4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x45DC;
                if g.should_yield() { return; }
                continue;
            }
            0x45DC => {
                g.tick(8); g.alu_cp(0x07);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x45F1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x45E0;
                if g.should_yield() { return; }
                continue;
            }
            0x45E0 => {
                g.tick(16); g.push16(0x45E3); g.pc = 0x4CB2; return;
            }
            0x45E3 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x45E4 => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(12); g.write8(0xC1F9, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x45EB => {
                g.tick(8); g.a = 0x00;
                g.tick(12); g.write8(0xC1F9, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x45F1 => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(8); g.alu_xor(0x04);
                g.tick(12); g.write8(0xC1F9, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x45FA => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0x28);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x463D;
                    return;
                }
                g.tick(8);
                g.pc = 0x4601;
                if g.should_yield() { return; }
                continue;
            }
            0x4601 => {
                g.tick(8); g.alu_cp(0xC1);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x462D;
                    return;
                }
                g.tick(8);
                g.pc = 0x4605;
                if g.should_yield() { return; }
                continue;
            }
            0x4605 => {
                g.tick(8); g.alu_cp(0x3C);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4635;
                    return;
                }
                g.tick(8);
                g.pc = 0x4609;
                if g.should_yield() { return; }
                continue;
            }
            0x4609 => {
                g.tick(8); g.alu_cp(0x52);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4645;
                    return;
                }
                g.tick(8);
                g.pc = 0x460D;
                if g.should_yield() { return; }
                continue;
            }
            0x460D => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(12); g.set_hl(0x464B);
                g.tick(16); g.push16(0x4616); g.pc = 0x1568; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3f_4616(g: &mut Gb) {
    loop {
        match g.pc {
            0x4616 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4639;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4618;
                if g.should_yield() { return; }
                continue;
            }
            0x4618 => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(12); g.set_hl(0x4653);
                g.tick(16); g.push16(0x4621); g.pc = 0x1568; return;
            }
            0x4621 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4641;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4623;
                if g.should_yield() { return; }
                continue;
            }
            0x4623 => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4641;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4629;
                if g.should_yield() { return; }
                continue;
            }
            0x4629 => {
                g.tick(8); g.a = 0x03;
                g.tick(12);
                g.pc = 0x4647;
                if g.should_yield() { return; }
                continue;
            }
            0x462D => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4645;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4633;
                if g.should_yield() { return; }
                continue;
            }
            0x4633 => {
                g.tick(12);
                g.pc = 0x4641;
                if g.should_yield() { return; }
                continue;
            }
            0x4635 => {
                g.tick(8); g.a = 0x03;
                g.tick(12);
                g.pc = 0x4647;
                if g.should_yield() { return; }
                continue;
            }
            0x4639 => {
                g.tick(8); g.a = 0x04;
                g.tick(12);
                g.pc = 0x4647;
                if g.should_yield() { return; }
                continue;
            }
            0x463D => {
                g.tick(8); g.a = 0x06;
                g.tick(12);
                g.pc = 0x4647;
                if g.should_yield() { return; }
                continue;
            }
            0x4641 => {
                g.tick(8); g.a = 0x01;
                g.tick(12);
                g.pc = 0x4647;
                if g.should_yield() { return; }
                continue;
            }
            0x4645 => {
                g.tick(8); g.a = 0x03;
                g.pc = 0x4647;
                if g.should_yield() { return; }
            }
            0x4647 => {
                g.tick(12); g.write8(0xD430, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x465B => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0x2F);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4673;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4662;
                if g.should_yield() { return; }
                continue;
            }
            0x4662 => {
                g.tick(8); g.alu_cp(0x32);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x467C;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4666;
                if g.should_yield() { return; }
                continue;
            }
            0x4666 => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(12); g.set_hl(0x468E);
                g.tick(16); g.push16(0x466F); g.pc = 0x1568; return;
            }
            0x466F => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4688;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4671;
                if g.should_yield() { return; }
                continue;
            }
            0x4671 => {
                g.tick(12);
                g.pc = 0x4684;
                if g.should_yield() { return; }
                continue;
            }
            0x4673 => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4688;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x467A;
                if g.should_yield() { return; }
                continue;
            }
            0x467A => {
                g.tick(12);
                g.pc = 0x4684;
                if g.should_yield() { return; }
                continue;
            }
            0x467C => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4684;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4682;
                if g.should_yield() { return; }
                continue;
            }
            0x4682 => {
                g.tick(12);
                g.pc = 0x4688;
                if g.should_yield() { return; }
                continue;
            }
            0x4684 => {
                g.tick(8); g.a = 0x00;
                g.tick(12);
                g.pc = 0x468A;
                if g.should_yield() { return; }
                continue;
            }
            0x4688 => {
                g.tick(8); g.a = 0x01;
                g.pc = 0x468A;
                if g.should_yield() { return; }
            }
            0x468A => {
                g.tick(12); g.write8(0xD430, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x469A => {
                g.tick(12); g.a = g.read8(0xD35D);
                g.tick(8); g.alu_cp(0xC1);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x46A7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x46A1;
                if g.should_yield() { return; }
                continue;
            }
            0x46A1 => {
                g.tick(8); g.alu_cp(0x31);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x46B0;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x46A5;
                if g.should_yield() { return; }
                continue;
            }
            0x46A5 => {
                g.tick(12);
                g.pc = 0x46BD;
                if g.should_yield() { return; }
                continue;
            }
            0x46A7 => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x46B9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x46AE;
                if g.should_yield() { return; }
                continue;
            }
            0x46AE => {
                g.tick(12);
                g.pc = 0x46BD;
                if g.should_yield() { return; }
                continue;
            }
            0x46B0 => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x46B9;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x46B7;
                if g.should_yield() { return; }
                continue;
            }
            0x46B7 => {
                g.tick(12);
                g.pc = 0x46BD;
                if g.should_yield() { return; }
                continue;
            }
            0x46B9 => {
                g.tick(8); g.a = 0x01;
                g.tick(12);
                g.pc = 0x46C1;
                if g.should_yield() { return; }
                continue;
            }
            0x46BD => {
                g.tick(8); g.a = 0x03;
                g.tick(12);
                g.pc = 0x46C1;
                if g.should_yield() { return; }
                continue;
            }
            0x46C1 => {
                g.tick(12); g.write8(0xD430, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x46C5 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD42F);
                g.tick(8);
                let v_t = g.read8(g.hl()) | 0x04; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3f_46cd(g: &mut Gb) {
    loop {
        match g.pc {
            0x46CD => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0xD42F);
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0xFB; g.write8(g.hl(), v_t);
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x46D5 => {
                g.tick(16); g.push16(0x46D8); g.pc = 0x46CD; return;
            }
            0x46D8 => {
                g.tick(16); g.push16(0x46DB); g.pc = 0x4727; return;
            }
            0x46DB => {
                if !g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x46DC;
                if g.should_yield() { return; }
                continue;
            }
            0x46DC => {
                g.tick(8); g.push16(g.bc());
                g.tick(16); g.push16(0x46E0); g.pc = 0x4D25; return;
            }
            0x46E0 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x46E2;
                if g.should_yield() { return; }
                continue;
            }
            0x46E2 => {
                g.tick(12); g.set_bc(0xC1F0);
                g.tick(12); g.set_hl(0x0001);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8);
                let v_t = g.read8(g.hl()); g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4745;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x46EE;
                if g.should_yield() { return; }
                continue;
            }
            0x46EE => {
                g.tick(12); g.a = g.read8(0xCFC3);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x476A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x46F6;
                if g.should_yield() { return; }
                continue;
            }
            0x46F6 => {
                g.tick(16); g.push16(0x46F9); g.pc = 0x154A; return;
            }
            0x46F9 => {
                if !g.flag_z() {
                    g.tick(16);
                    g.pc = 0x476A;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x46FC;
                if g.should_yield() { return; }
                continue;
            }
            0x46FC => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_and(0x7F);
                g.tick(8); g.alu_cp(0x0A);
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4704;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4703;
                if g.should_yield() { return; }
                continue;
            }
            0x4703 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x4704;
                if g.should_yield() { return; }
            }
            0x4704 => {
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0x4710);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); g.pc = g.hl(); return;
            }
            0x4726 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4727 => {
                g.tick(16); g.push16(0x472A); g.pc = 0x44DD; return;
            }
            0x472A => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x473B;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x472C;
                if g.should_yield() { return; }
                continue;
            }
            0x472C => {
                g.tick(12); g.a = g.read8(0xC1F1);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4739;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4732;
                if g.should_yield() { return; }
                continue;
            }
            0x4732 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x4737); g.pc = 0x4534; return;
            }
            0x4737 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.pc = 0x4739;
                if g.should_yield() { return; }
            }
            0x4739 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x473B => {
                g.tick(12); g.set_hl(0xC1F2);
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.write8(g.hl(), 0x00);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4745 => {
                g.tick(12); g.set_hl(0x0001);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8);
                let v_t = g.read8(g.hl()) & 0x7F; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x0100);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x4753); g.pc = 0x154A; return;
            }
            0x4753 => {
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x475F;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4755;
                if g.should_yield() { return; }
                continue;
            }
            0x4755 => {
                g.tick(12); g.a = g.read8(0xC109);
                g.tick(8); g.alu_xor(0x04);
                g.tick(12); g.set_hl(0x0009);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x475F;
                if g.should_yield() { return; }
            }
            0x475F => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_hl(0x0007);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x4769); g.pc = 0x4A99; return;
            }
            0x4769 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x476A => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_hl(0x0007);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x4774); g.pc = 0x4A99; return;
            }
            0x4774 => {
                g.tick(16); g.push16(0x4777); g.pc = 0x482E; return;
            }
            0x4777 => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4783;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4779;
                if g.should_yield() { return; }
                continue;
            }
            0x4779 => {
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0x5012);
                g.tick(8); g.b = 0x01;
                g.tick(16); g.push16(0x4782); g.pc = 0x3E84; return;
            }
            0x4782 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.pc = 0x4783;
                if g.should_yield() { return; }
            }
            0x4783 => {
                g.tick(12); g.set_hl(0x0001);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.write8(g.hl(), 0x01);
                g.tick(12); g.set_hl(0x0100);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.write8(g.hl(), 0x00);
                g.tick(16); g.push16(0x4792); g.pc = 0x4BA1; return;
            }
            0x4792 => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4793 => {
                g.tick(16); g.push16(0x4796); g.pc = 0x4BA1; return;
            }
            0x4796 => {
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0x5012);
                g.tick(8); g.b = 0x01;
                g.tick(16); g.push16(0x479F); g.pc = 0x3E84; return;
            }
            0x479F => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(12); g.set_hl(0x0002);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.write8(g.hl(), 0x01);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3f_47aa(g: &mut Gb) {
    loop {
        match g.pc {
            0x47AA => {
                g.tick(16); g.push16(0x47AD); g.pc = 0x4C92; return;
            }
            0x47AD => {
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x4803;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x47B0;
                if g.should_yield() { return; }
                continue;
            }
            0x47B0 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.h = 0x00;
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(8); g.alu_add_hl(g.hl());
                g.tick(12); g.set_de(0x47E3);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.h; g.d = v_t;
                g.tick(4); let v_t = g.l; g.e = v_t;
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.set_hl(0x0009);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(4); g.a = g.read8(g.de());
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(12); g.set_hl(0x0005);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.set_de(g.de().wrapping_add(1));
                g.tick(4); g.a = g.read8(g.de());
                g.tick(12); g.set_hl(0x0001);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.alu_cp(0x04);
                if g.flag_z() {
                    g.tick(16);
                    g.pc = 0x4A0A;
                    return;
                }
                g.tick(12);
                g.pc = 0x47DA;
                if g.should_yield() { return; }
                continue;
            }
            0x47DA => {
                g.tick(16); g.push16(0x47DD); g.pc = 0x4D17; return;
            }
            0x47DD => {
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x49DF;
                    return;
                }
                g.tick(12);
                g.pc = 0x47E0;
                if g.should_yield() { return; }
                continue;
            }
            0x47E0 => {
                g.tick(16);
                g.pc = 0x49B4;
                return;
            }
            0x47E7 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4);
                g.tick(8); g.push16(0x47EA); g.pc = 0x0038; return;
            }
            0x47EA => {
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(12); g.write8(0x00FF, (g.sp & 0xFF) as u8); g.write8(0x0100, (g.sp >> 8) as u8);
                g.tick(8); g.set_bc(g.bc().wrapping_add(1));
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(12); g.set_bc(0x0300);
                g.tick(4);
                g.tick(4);
                g.tick(12); g.set_bc(0x0404);
                g.tick(4);
                g.tick(8); g.push16(0x47FA); g.pc = 0x0038; return;
            }
            0x47FA => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12); g.write8(0x00FF, (g.sp & 0xFF) as u8); g.write8(0x0100, (g.sp >> 8) as u8);
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(4); let v_r = g.alu_inc(g.c); g.c = v_r;
                g.tick(12); g.set_bc(0x0400);
                g.pc = 0x4803;
                if g.should_yield() { return; }
            }
            0x4803 => {
                g.tick(16); g.push16(0x4806); g.pc = 0x4AE2; return;
            }
            0x4806 => {
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4807;
                if g.should_yield() { return; }
                continue;
            }
            0x4807 => {
                g.tick(12); g.set_hl(0x0100);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4823;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x480E;
                if g.should_yield() { return; }
                continue;
            }
            0x480E => {
                g.tick(8); g.push16(g.hl());
                g.tick(16); g.push16(0x4812); g.pc = 0x4CEE; return;
            }
            0x4812 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.alu_cp(0x05);
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4842;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4817;
                if g.should_yield() { return; }
                continue;
            }
            0x4817 => {
                g.tick(8); g.write8(g.hl(), 0x20);
                g.tick(16); g.push16(0x481C); g.pc = 0x3E6D; return;
            }
            0x481C => {
                g.tick(8); g.alu_and(0x0C);
                g.tick(12); g.set_hl(0x0009);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x4823;
                if g.should_yield() { return; }
            }
            0x4823 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.set_hl(0x0007);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16); g.push16(0x482D); g.pc = 0x4A99; return;
            }
            0x482D => {
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x482E => {
                g.tick(12); g.a = g.read8(0xCFC4);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4833;
                if g.should_yield() { return; }
                continue;
            }
            0x4833 => {
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4835 => {
                g.tick(12); g.set_hl(0x0100);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.write8(g.hl(), 0x10);
                g.tick(12); g.set_hl(0x0001);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.write8(g.hl(), 0x01);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4842 => {
                g.tick(12); g.set_hl(0x0000);
                g.tick(8); g.push16(g.af());
                g.tick(16); g.push16(0x4849); g.pc = 0x3E6D; return;
            }
            0x4849 => {
                g.tick(8); g.a = g.read8(0xFFD3);
                g.tick(8); g.alu_and(0x03);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0x485A);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.h = v_t;
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);
                g.tick(4); g.pc = g.hl(); return;
            }
            0x4862 => {
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(8); g.alu_and(0x0C);
                g.tick(12); g.set_hl(0x0009);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x0001);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.write8(g.hl(), 0x06);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(12); g.write8(0xD431, g.a);
                g.tick(12); g.write8(0xD432, g.a);
                g.tick(12); g.set_hl(0x0100);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.write8(g.hl(), 0x11);
                g.pc = 0x487F;
                if g.should_yield() { return; }
            }
            0x487F => {
                g.tick(12); g.a = g.read8(0xD431);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.a = g.read8(0xD432);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(16); g.push16(0x488A); g.pc = 0x482E; return;
            }
            0x488A => {
                if g.flag_c() {
                    g.tick(12);
                    g.pc = 0x48C7;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x488C;
                if g.should_yield() { return; }
                continue;
            }
            0x488C => {
                g.tick(16); g.push16(0x488F); g.pc = 0x46C5; return;
            }
            0x488F => {
                g.tick(12); g.set_hl(0x0004);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.set_hl(0x0100);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(8); g.alu_add(0xD6);
                g.tick(4); let v_t = g.a; g.l = v_t;
                g.tick(8); g.a = 0x48;
                g.tick(8); g.alu_adc(0x00);
                g.tick(4); let v_t = g.a; g.h = v_t;
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(12); g.write8(0xD431, g.a);
                g.tick(4); let v_t = g.e; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(12); g.write8(0xD432, g.a);
                g.tick(4); let v_t = g.d; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.set_hl(0x0004);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.e; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x0100);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x48C4;
                if g.should_yield() { return; }
                continue;
            }
            0x48C4 => {
                g.tick(16);
                g.pc = 0x4835;
                if g.should_yield() { return; }
                continue;
            }
            0x48C7 => {
                g.tick(12); g.set_hl(0x0004);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(16);
                g.pc = 0x4835;
                if g.should_yield() { return; }
                continue;
            }
            0x48F8 => {
                g.tick(12); g.set_hl(0x0001);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.write8(g.hl(), 0x07);
                g.tick(12); g.set_hl(0x0100);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.write8(g.hl(), 0x30);
                g.pc = 0x4904;
                if g.should_yield() { return; }
            }
            0x4904 => {
                g.tick(16); g.push16(0x4907); g.pc = 0x482E; return;
            }
            0x4907 => {
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x4835;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(12);
                g.pc = 0x490A;
                if g.should_yield() { return; }
                continue;
            }
            0x490A => {
                g.tick(16); g.push16(0x490D); g.pc = 0x46C5; return;
            }
            0x490D => {
                g.tick(12); g.set_hl(0x0007);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.alu_cp(0x08);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x491F;
                    return;
                }
                g.tick(8);
                g.pc = 0x4918;
                if g.should_yield() { return; }
                continue;
            }
            0x4918 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x03);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x491F;
                return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3f_491f(g: &mut Gb) {
    loop {
        match g.pc {
            0x491F => {
                g.tick(16); g.push16(0x4922); g.pc = 0x4A99; return;
            }
            0x4922 => {
                g.tick(12); g.set_hl(0x0100);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4928;
                if g.should_yield() { return; }
                continue;
            }
            0x4928 => {
                g.tick(16);
                g.pc = 0x4835;
                return;
            }
            0x492B => {
                g.tick(12); g.set_hl(0x0100);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.write8(g.hl(), 0x20);
                g.tick(12); g.set_hl(0x0001);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.write8(g.hl(), 0x08);
                g.pc = 0x4937;
                if g.should_yield() { return; }
            }
            0x4937 => {
                g.tick(16); g.push16(0x493A); g.pc = 0x482E; return;
            }
            0x493A => {
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x4835;
                    return;
                }
                g.tick(12);
                g.pc = 0x493D;
                if g.should_yield() { return; }
                continue;
            }
            0x493D => {
                g.tick(16); g.push16(0x4940); g.pc = 0x46C5; return;
            }
            0x4940 => {
                g.tick(12); g.set_hl(0x0007);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.alu_cp(0x08);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4951;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x494B;
                if g.should_yield() { return; }
                continue;
            }
            0x494B => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(8); g.alu_xor(0x01);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x4951;
                if g.should_yield() { return; }
            }
            0x4951 => {
                g.tick(16); g.push16(0x4954); g.pc = 0x4A99; return;
            }
            0x4954 => {
                g.tick(12); g.set_hl(0x0100);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x495A;
                if g.should_yield() { return; }
                continue;
            }
            0x495A => {
                g.tick(16);
                g.pc = 0x4835;
                return;
            }
            0x495D => {
                g.tick(12); g.set_hl(0x0100);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.write8(g.hl(), 0x20);
                g.tick(12); g.set_hl(0x0001);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.write8(g.hl(), 0x09);
                g.pc = 0x4969;
                if g.should_yield() { return; }
            }
            0x4969 => {
                g.tick(16); g.push16(0x496C); g.pc = 0x482E; return;
            }
            0x496C => {
                if g.flag_c() {
                    g.tick(16);
                    g.pc = 0x4835;
                    return;
                }
                g.tick(12);
                g.pc = 0x496F;
                if g.should_yield() { return; }
                continue;
            }
            0x496F => {
                g.tick(16); g.push16(0x4972); g.pc = 0x46C5; return;
            }
            0x4972 => {
                g.tick(12); g.set_hl(0x0007);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.alu_cp(0x08);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4988;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x497D;
                if g.should_yield() { return; }
                continue;
            }
            0x497D => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(12); g.set_hl(0x0009);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(16); g.push16(0x4987); g.pc = 0x4994; return;
            }
            0x4987 => {
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.pc = 0x4988;
                if g.should_yield() { return; }
            }
            0x4988 => {
                g.tick(16); g.push16(0x498B); g.pc = 0x4A99; return;
            }
            0x498B => {
                g.tick(12); g.set_hl(0x0100);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4991;
                if g.should_yield() { return; }
                continue;
            }
            0x4991 => {
                g.tick(16);
                g.pc = 0x4835;
                return;
            }
            0x4994 => {
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_hl(0x49AC);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.pc = 0x4999;
                if g.should_yield() { return; }
            }
            0x4999 => {
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4999;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x499D;
                if g.should_yield() { return; }
                continue;
            }
            0x499D => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x49B4 => {
                g.tick(12); g.set_hl(0x0100);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.write8(g.hl(), 0x08);
                g.tick(12); g.set_hl(0x0001);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.write8(g.hl(), 0x03);
                g.tick(16); g.push16(0x49C3); g.pc = 0x4A38; return;
            }
            0x49C3 => {
                g.tick(16); g.push16(0x49C6); g.pc = 0x4A4B; return;
            }
            0x49C6 => {
                g.tick(16); g.push16(0x49C9); g.pc = 0x4A7E; return;
            }
            0x49C9 => {
                g.tick(16); g.push16(0x49CC); g.pc = 0x4A99; return;
            }
            0x49CC => {
                g.tick(12); g.set_hl(0x0100);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x49D2;
                if g.should_yield() { return; }
                continue;
            }
            0x49D2 => {
                g.tick(16); g.push16(0x49D5); g.pc = 0x4A75; return;
            }
            0x49D5 => {
                g.tick(16); g.push16(0x49D8); g.pc = 0x4CB2; return;
            }
            0x49D8 => {
                g.tick(12); g.set_hl(0x0001);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.write8(g.hl(), 0x01);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x49DF => {
                g.tick(12); g.set_hl(0x0100);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.write8(g.hl(), 0x04);
                g.tick(12); g.set_hl(0x0001);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.write8(g.hl(), 0x05);
                g.tick(16); g.push16(0x49EE); g.pc = 0x4A38; return;
            }
            0x49EE => {
                g.tick(16); g.push16(0x49F1); g.pc = 0x4A59; return;
            }
            0x49F1 => {
                g.tick(16); g.push16(0x49F4); g.pc = 0x4A7E; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3f_49f4(g: &mut Gb) {
    loop {
        match g.pc {
            0x49F4 => {
                g.tick(16); g.push16(0x49F7); g.pc = 0x4A99; return;
            }
            0x49F7 => {
                g.tick(12); g.set_hl(0x0100);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x49FD;
                if g.should_yield() { return; }
                continue;
            }
            0x49FD => {
                g.tick(16); g.push16(0x4A00); g.pc = 0x4A75; return;
            }
            0x4A00 => {
                g.tick(16); g.push16(0x4A03); g.pc = 0x4CB2; return;
            }
            0x4A03 => {
                g.tick(12); g.set_hl(0x0001);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.write8(g.hl(), 0x01);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4A0A => {
                g.tick(12); g.set_hl(0x0100);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.write8(g.hl(), 0x08);
                g.tick(12); g.set_hl(0x0001);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.write8(g.hl(), 0x04);
                g.tick(16); g.push16(0x4A19); g.pc = 0x4A38; return;
            }
            0x4A19 => {
                g.tick(16); g.push16(0x4A1C); g.pc = 0x4A38; return;
            }
            0x4A1C => {
                g.tick(16); g.push16(0x4A1F); g.pc = 0x4A59; return;
            }
            0x4A1F => {
                g.tick(16); g.push16(0x4A22); g.pc = 0x4A7E; return;
            }
            0x4A22 => {
                g.tick(16); g.push16(0x4A25); g.pc = 0x4A99; return;
            }
            0x4A25 => {
                g.tick(12); g.set_hl(0x0100);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4A2B;
                if g.should_yield() { return; }
                continue;
            }
            0x4A2B => {
                g.tick(16); g.push16(0x4A2E); g.pc = 0x4A75; return;
            }
            0x4A2E => {
                g.tick(16); g.push16(0x4A31); g.pc = 0x4CB2; return;
            }
            0x4A31 => {
                g.tick(12); g.set_hl(0x0001);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.write8(g.hl(), 0x01);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4A38 => {
                g.tick(12); g.set_hl(0x0003);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.read8(g.hl()); g.d = v_t;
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
            0x4A4B => {
                g.tick(12); g.a = g.read8(0xD6FF);
                g.tick(8); g.alu_cp(0x01);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A68;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A52;
                if g.should_yield() { return; }
                continue;
            }
            0x4A52 => {
                g.tick(12); g.a = g.read8(0xD735);
                g.tick(8);
                let v_t = g.a; g.cb_bit(6, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A68;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A59;
                if g.should_yield() { return; }
                continue;
            }
            0x4A59 => {
                g.tick(12); g.set_hl(0x0003);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4A68 => {
                g.tick(12); g.set_hl(0x0003);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));
                g.tick(4); let v_t = g.a; g.alu_add(v_t);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_add(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4A75 => {
                g.tick(12); g.set_hl(0x0003);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4A7E => {
                g.tick(16); g.push16(0x4A81); g.pc = 0x4DAD; return;
            }
            0x4A81 => {
                g.tick(8); g.d = 0x02;
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4A87;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A85;
                if g.should_yield() { return; }
                continue;
            }
            0x4A85 => {
                g.tick(8); g.d = 0x05;
                g.pc = 0x4A87;
                if g.should_yield() { return; }
            }
            0x4A87 => {
                g.tick(12); g.set_hl(0x0007);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4A91;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4A90;
                if g.should_yield() { return; }
                continue;
            }
            0x4A90 => {
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.pc = 0x4A91;
                if g.should_yield() { return; }
            }
            0x4A91 => {
                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));
                if !g.flag_z() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4A93;
                if g.should_yield() { return; }
                continue;
            }
            0x4A93 => {
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_inc(g.a); g.a = v_r;
                g.tick(8); g.alu_and(0x03);
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4A99 => {
                g.tick(12); g.a = g.read8(0xD42F);
                g.tick(8);
                let v_t = g.a; g.cb_bit(3, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4AD1;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4AA0;
                if g.should_yield() { return; }
                continue;
            }
            0x4AA0 => {
                g.tick(12); g.set_hl(0x010E);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_r = g.alu_dec(g.a); g.a = v_r;
                g.tick(8);
                let v_r = g.cb_swap(g.a); g.a = v_r;
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xD735);
                g.tick(8);
                let v_t = g.a; g.cb_bit(7, v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4AD8;
                    return;
                }
                g.tick(8);
                g.pc = 0x4AB0;
                if g.should_yield() { return; }
                continue;
            }
            0x4AB0 => {
                g.tick(12); g.set_hl(0x0009);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xCFC3);
                g.tick(8);
                let v_t = g.a; g.cb_bit(0, v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4AC4;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4ABE;
                if g.should_yield() { return; }
                continue;
            }
            0x4ABE => {
                g.tick(16); g.push16(0x4AC1); g.pc = 0x4AE2; return;
            }
            0x4AC1 => {
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4AC2;
                if g.should_yield() { return; }
                continue;
            }
            0x4AC2 => {
                g.tick(12);
                g.pc = 0x4ACB;
                if g.should_yield() { return; }
                continue;
            }
            0x4AC4 => {
                g.tick(12); g.set_hl(0x0008);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.d; g.a = v_t;
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_or(v_t);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.pc = 0x4ACB;
                if g.should_yield() { return; }
            }
            0x4ACB => {
                g.tick(12); g.set_hl(0x0002);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.d; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4AD1 => {
                g.tick(12); g.set_hl(0x0002);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(8); g.pc = g.pop16(); return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

pub fn f_3f_4ad8(g: &mut Gb) {
    loop {
        match g.pc {
            0x4AD8 => {
                g.tick(12); g.a = g.read8(0xC102);
                g.tick(8); g.alu_and(0x0F);
                g.tick(4); let v_t = g.d; g.alu_or(v_t);
                g.tick(12); g.write8(0xC1F2, g.a);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4AE2 => {
                g.tick(12); g.set_hl(0x0104);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4AFF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4AEE;
                if g.should_yield() { return; }
                continue;
            }
            0x4AEE => {
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.read8(g.hl()); g.alu_cp(v_t);
                if !g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4AFF;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4AF7;
                if g.should_yield() { return; }
                continue;
            }
            0x4AF7 => {
                g.tick(12); g.set_hl(0x0002);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4AFF => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4B01 => {
                g.tick(8); g.push16(g.bc());
                g.tick(8); g.push16(g.de());
                g.tick(8); g.push16(g.hl());
                g.tick(12); g.set_bc(0xC1F0);
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.set_hl(0x0104);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.e; g.alu_sub(v_t);
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4B30;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B1C;
                if g.should_yield() { return; }
                continue;
            }
            0x4B1C => {
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4B26;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B20;
                if g.should_yield() { return; }
                continue;
            }
            0x4B20 => {
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4B26;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B24;
                if g.should_yield() { return; }
                continue;
            }
            0x4B24 => {
                g.tick(12);
                g.pc = 0x4B48;
                if g.should_yield() { return; }
                continue;
            }
            0x4B26 => {
                g.tick(12); g.set_hl(0x0105);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4B43;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B2E;
                if g.should_yield() { return; }
                continue;
            }
            0x4B2E => {
                g.tick(12);
                g.pc = 0x4B48;
                if g.should_yield() { return; }
                continue;
            }
            0x4B30 => {
                g.tick(12); g.set_hl(0x0105);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_sub(v_t);
                g.tick(8); g.alu_cp(0xFF);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4B43;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B3A;
                if g.should_yield() { return; }
                continue;
            }
            0x4B3A => {
                g.tick(8); g.alu_cp(0x01);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4B43;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B3E;
                if g.should_yield() { return; }
                continue;
            }
            0x4B3E => {
                g.tick(4); let v_t = g.a; g.alu_and(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4B43;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B41;
                if g.should_yield() { return; }
                continue;
            }
            0x4B41 => {
                g.tick(12);
                g.pc = 0x4B48;
                if g.should_yield() { return; }
                continue;
            }
            0x4B43 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); g.f = (g.f & 0x80) | 0x10;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4B48 => {
                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4B4D => {
                g.tick(16); g.push16(0x4B50); g.pc = 0x4B52; return;
            }
            0x4B50 => {
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4B52 => {
                g.tick(12); g.set_bc(0xC1F0);
                g.tick(12); g.a = g.read8(0xD361);
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.a; g.d = v_t;
                g.tick(12); g.a = g.read8(0xD360);
                g.tick(8); g.alu_add(0x04);
                g.tick(4); let v_t = g.a; g.e = v_t;
                g.tick(12); g.set_hl(0x0104);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.e; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4B71;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B69;
                if g.should_yield() { return; }
                continue;
            }
            0x4B62 => {
                g.tick(4); let v_r = g.alu_inc(g.b); g.b = v_r;
                g.tick(12); g.set_bc(0x7E09);
                g.tick(4); let v_t = g.e; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4B71;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B69;
                if g.should_yield() { return; }
                continue;
            }
            0x4B69 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4B6E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B6B;
                if g.should_yield() { return; }
                continue;
            }
            0x4B6B => {
                g.tick(8); g.a = 0x04;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4B6E => {
                g.tick(8); g.a = 0x00;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4B71 => {
                g.tick(12); g.set_hl(0x0105);
                g.tick(8); g.alu_add_hl(g.bc());
                g.tick(4); let v_t = g.read8(g.hl()); g.a = v_t;
                g.tick(4); let v_t = g.d; g.alu_cp(v_t);
                if g.flag_z() {
                    g.tick(12);
                    g.pc = 0x4B81;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B79;
                if g.should_yield() { return; }
                continue;
            }
            0x4B79 => {
                if !g.flag_c() {
                    g.tick(12);
                    g.pc = 0x4B7E;
                    if g.should_yield() { return; }
                    continue;
                }
                g.tick(8);
                g.pc = 0x4B7B;
                if g.should_yield() { return; }
                continue;
            }
            0x4B7B => {
                g.tick(8); g.a = 0x08;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4B7E => {
                g.tick(8); g.a = 0x0C;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4B81 => {
                g.tick(8); g.a = 0xFF;
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4B84 => {
                g.tick(8); g.push16(g.bc());
                g.tick(12); g.set_hl(0xD436);
                g.tick(8); g.write8(g.hl(), 0xFF);
                g.tick(8); g.set_hl(g.hl().wrapping_add(1));
                g.tick(12); g.set_bc(0x0010);
                g.tick(4); let v_t = g.a; g.alu_xor(v_t);
                g.tick(16); g.push16(0x4B92); g.pc = 0x166E; return;
            }
            0x4B92 => {
                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4B94 => {
                g.tick(12); g.set_hl(0xD436);
                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);
                g.tick(4); let v_t = g.read8(g.hl()); g.e = v_t;
                g.tick(8); g.d = 0x00;
                g.tick(12); g.set_hl(0xD437);
                g.tick(8); g.alu_add_hl(g.de());
                g.tick(4); let v_t = g.a; g.write8(g.hl(), v_t);
                g.tick(8); g.pc = g.pop16(); return;
            }
            0x4BA1 => {
                g.tick(16); g.push16(0x4BA4); g.pc = 0x4B84; return;
            }
            0x4BA4 => {
                g.tick(16); g.push16(0x4BA7); g.pc = 0x4BAC; return;
            }
            0x4BA7 => {
                if g.flag_c() {
                    g.tick(12); g.pc = g.pop16(); return;
                }
                g.tick(8);
                g.pc = 0x4BA8;
                if g.should_yield() { return; }
                continue;
            }
            0x4BA8 => {
                g.tick(16); g.push16(0x4BAB); g.pc = 0x4B94; return;
            }
            _ => { g.on_uncompiled(); return; }
        }
    }
}

