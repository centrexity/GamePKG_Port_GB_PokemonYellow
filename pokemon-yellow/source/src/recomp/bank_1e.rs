// Static PC dispatcher for Pokemon Yellow ROM bank 0x1E.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x4000 && v_pc <= 0x50C6 {
        if v_pc >= 0x4000 && v_pc <= 0x4142 { crate::recomp::b_1e_0::f_1e_4000(g); return; }
        if v_pc >= 0x4146 && v_pc <= 0x45EB { crate::recomp::b_1e_0::f_1e_4146(g); return; }
        if v_pc >= 0x45ED && v_pc <= 0x4686 { crate::recomp::b_1e_0::f_1e_45ed(g); return; }
        if v_pc >= 0x4687 && v_pc <= 0x489D { crate::recomp::b_1e_0::f_1e_4687(g); return; }
        if v_pc >= 0x48A0 && v_pc <= 0x4DC1 { crate::recomp::b_1e_0::f_1e_48a0(g); return; }
        if v_pc >= 0x4DC6 && v_pc <= 0x4E94 { crate::recomp::b_1e_0::f_1e_4dc6(g); return; }
        if v_pc >= 0x4E97 && v_pc <= 0x4FDD { crate::recomp::b_1e_0::f_1e_4e97(g); return; }
        if v_pc >= 0x4FE6 && v_pc <= 0x50C6 { crate::recomp::b_1e_0::f_1e_4fe6(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x50CB && v_pc <= 0x585E {
        if v_pc >= 0x50CB && v_pc <= 0x5236 { crate::recomp::b_1e_1::f_1e_50cb(g); return; }
        if v_pc >= 0x523B && v_pc <= 0x5338 { crate::recomp::b_1e_1::f_1e_523b(g); return; }
        if v_pc >= 0x533D && v_pc <= 0x541B { crate::recomp::b_1e_1::f_1e_533d(g); return; }
        if v_pc >= 0x5420 && v_pc <= 0x54CD { crate::recomp::b_1e_1::f_1e_5420(g); return; }
        if v_pc >= 0x54D4 && v_pc <= 0x55CD { crate::recomp::b_1e_1::f_1e_54d4(g); return; }
        if v_pc >= 0x55D2 && v_pc <= 0x56B1 { crate::recomp::b_1e_1::f_1e_55d2(g); return; }
        if v_pc >= 0x56B7 && v_pc <= 0x5760 { crate::recomp::b_1e_1::f_1e_56b7(g); return; }
        if v_pc >= 0x5763 && v_pc <= 0x585E { crate::recomp::b_1e_1::f_1e_5763(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x5863 && v_pc <= 0x7D18 {
        if v_pc >= 0x5863 && v_pc <= 0x5938 { crate::recomp::b_1e_2::f_1e_5863(g); return; }
        if v_pc >= 0x593B && v_pc <= 0x59FF { crate::recomp::b_1e_2::f_1e_593b(g); return; }
        if v_pc >= 0x5A07 && v_pc <= 0x5E45 { crate::recomp::b_1e_2::f_1e_5a07(g); return; }
        if v_pc >= 0x5E4A && v_pc <= 0x5F66 { crate::recomp::b_1e_2::f_1e_5e4a(g); return; }
        if v_pc >= 0x5F6C && v_pc <= 0x6067 { crate::recomp::b_1e_2::f_1e_5f6c(g); return; }
        if v_pc >= 0x606B && v_pc <= 0x6181 { crate::recomp::b_1e_2::f_1e_606b(g); return; }
        if v_pc >= 0x63BE && v_pc <= 0x7C25 { crate::recomp::b_1e_2::f_1e_63be(g); return; }
        if v_pc >= 0x7C29 && v_pc <= 0x7D18 { crate::recomp::b_1e_2::f_1e_7c29(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x7D1D && v_pc <= 0x7FD7 {
        if v_pc >= 0x7D1D && v_pc <= 0x7DDB { crate::recomp::b_1e_3::f_1e_7d1d(g); return; }
        if v_pc >= 0x7DDF && v_pc <= 0x7E63 { crate::recomp::b_1e_3::f_1e_7ddf(g); return; }
        if v_pc >= 0x7E65 && v_pc <= 0x7F18 { crate::recomp::b_1e_3::f_1e_7e65(g); return; }
        if v_pc >= 0x7F1B && v_pc <= 0x7FA1 { crate::recomp::b_1e_3::f_1e_7f1b(g); return; }
        if v_pc >= 0x7FAF && v_pc <= 0x7FD7 { crate::recomp::b_1e_3::f_1e_7faf(g); return; }
        g.on_uncompiled();
        return;
    }
    g.on_uncompiled();
}
