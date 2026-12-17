// Static PC dispatcher for Pokemon Yellow ROM bank 0x04.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x4127 && v_pc <= 0x5CE2 {
        if v_pc >= 0x4127 && v_pc <= 0x4FBE { crate::recomp::b_04_0::f_04_4127(g); return; }
        if v_pc >= 0x4FC1 && v_pc <= 0x5084 { crate::recomp::b_04_0::f_04_4fc1(g); return; }
        if v_pc >= 0x5086 && v_pc <= 0x5517 { crate::recomp::b_04_0::f_04_5086(g); return; }
        if v_pc >= 0x5523 && v_pc <= 0x5620 { crate::recomp::b_04_0::f_04_5523(g); return; }
        if v_pc >= 0x5624 && v_pc <= 0x57BD { crate::recomp::b_04_0::f_04_5624(g); return; }
        if v_pc >= 0x57C5 && v_pc <= 0x58D3 { crate::recomp::b_04_0::f_04_57c5(g); return; }
        if v_pc >= 0x58DB && v_pc <= 0x5A8D { crate::recomp::b_04_0::f_04_58db(g); return; }
        if v_pc >= 0x5A92 && v_pc <= 0x5CE2 { crate::recomp::b_04_0::f_04_5a92(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x5CE7 && v_pc <= 0x7919 {
        if v_pc >= 0x5CE7 && v_pc <= 0x5DBB { crate::recomp::b_04_1::f_04_5ce7(g); return; }
        if v_pc >= 0x5DC0 && v_pc <= 0x5EB9 { crate::recomp::b_04_1::f_04_5dc0(g); return; }
        if v_pc >= 0x5EBB && v_pc <= 0x5FAD { crate::recomp::b_04_1::f_04_5ebb(g); return; }
        if v_pc >= 0x5FB4 && v_pc <= 0x60C2 { crate::recomp::b_04_1::f_04_5fb4(g); return; }
        if v_pc >= 0x60C5 && v_pc <= 0x61BF { crate::recomp::b_04_1::f_04_60c5(g); return; }
        if v_pc >= 0x61C2 && v_pc <= 0x62C5 { crate::recomp::b_04_1::f_04_61c2(g); return; }
        if v_pc >= 0x62CE && v_pc <= 0x77DD { crate::recomp::b_04_1::f_04_62ce(g); return; }
        if v_pc >= 0x7808 && v_pc <= 0x7919 { crate::recomp::b_04_1::f_04_7808(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x791D && v_pc <= 0x7C7C {
        if v_pc >= 0x791D && v_pc <= 0x7C7C { crate::recomp::b_04_2::f_04_791d(g); return; }
        g.on_uncompiled();
        return;
    }
    g.on_uncompiled();
}
