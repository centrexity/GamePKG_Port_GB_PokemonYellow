// Static PC dispatcher for Pokemon Yellow ROM bank 0x3F.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x429F && v_pc <= 0x4BA8 {
        if v_pc >= 0x429F && v_pc <= 0x4560 { crate::recomp::b_3f_0::f_3f_429f(g); return; }
        if v_pc >= 0x4564 && v_pc <= 0x460D { crate::recomp::b_3f_0::f_3f_4564(g); return; }
        if v_pc >= 0x4616 && v_pc <= 0x46C5 { crate::recomp::b_3f_0::f_3f_4616(g); return; }
        if v_pc >= 0x46CD && v_pc <= 0x479F { crate::recomp::b_3f_0::f_3f_46cd(g); return; }
        if v_pc >= 0x47AA && v_pc <= 0x4918 { crate::recomp::b_3f_0::f_3f_47aa(g); return; }
        if v_pc >= 0x491F && v_pc <= 0x49F1 { crate::recomp::b_3f_0::f_3f_491f(g); return; }
        if v_pc >= 0x49F4 && v_pc <= 0x4AD1 { crate::recomp::b_3f_0::f_3f_49f4(g); return; }
        if v_pc >= 0x4AD8 && v_pc <= 0x4BA8 { crate::recomp::b_3f_0::f_3f_4ad8(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x4BAB && v_pc <= 0x5511 {
        if v_pc >= 0x4BAB && v_pc <= 0x4C21 { crate::recomp::b_3f_1::f_3f_4bab(g); return; }
        if v_pc >= 0x4C22 && v_pc <= 0x4CB8 { crate::recomp::b_3f_1::f_3f_4c22(g); return; }
        if v_pc >= 0x4CBF && v_pc <= 0x4D80 { crate::recomp::b_3f_1::f_3f_4cbf(g); return; }
        if v_pc >= 0x4D82 && v_pc <= 0x4E73 { crate::recomp::b_3f_1::f_3f_4d82(g); return; }
        if v_pc >= 0x4E7A && v_pc <= 0x4FC5 { crate::recomp::b_3f_1::f_3f_4e7a(g); return; }
        if v_pc >= 0x4FC7 && v_pc <= 0x50C7 { crate::recomp::b_3f_1::f_3f_4fc7(g); return; }
        if v_pc >= 0x50C9 && v_pc <= 0x52E3 { crate::recomp::b_3f_1::f_3f_50c9(g); return; }
        if v_pc >= 0x52EB && v_pc <= 0x5511 { crate::recomp::b_3f_1::f_3f_52eb(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x5514 && v_pc <= 0x60C3 {
        if v_pc >= 0x5514 && v_pc <= 0x55C5 { crate::recomp::b_3f_2::f_3f_5514(g); return; }
        if v_pc >= 0x55C9 && v_pc <= 0x5698 { crate::recomp::b_3f_2::f_3f_55c9(g); return; }
        if v_pc >= 0x569B && v_pc <= 0x571F { crate::recomp::b_3f_2::f_3f_569b(g); return; }
        if v_pc >= 0x5721 && v_pc <= 0x58CD { crate::recomp::b_3f_2::f_3f_5721(g); return; }
        if v_pc >= 0x58D0 && v_pc <= 0x59E4 { crate::recomp::b_3f_2::f_3f_58d0(g); return; }
        if v_pc >= 0x59E7 && v_pc <= 0x5ACA { crate::recomp::b_3f_2::f_3f_59e7(g); return; }
        if v_pc >= 0x5ACF && v_pc <= 0x5BBD { crate::recomp::b_3f_2::f_3f_5acf(g); return; }
        if v_pc >= 0x5BC8 && v_pc <= 0x60C3 { crate::recomp::b_3f_2::f_3f_5bc8(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x60C4 && v_pc <= 0x7E19 {
        if v_pc >= 0x60C4 && v_pc <= 0x618F { crate::recomp::b_3f_3::f_3f_60c4(g); return; }
        if v_pc >= 0x6192 && v_pc <= 0x6476 { crate::recomp::b_3f_3::f_3f_6192(g); return; }
        if v_pc >= 0x6479 && v_pc <= 0x7E19 { crate::recomp::b_3f_3::f_3f_6479(g); return; }
        g.on_uncompiled();
        return;
    }
    g.on_uncompiled();
}
