// Static PC dispatcher for Pokemon Yellow ROM bank 0x10.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x4000 && v_pc <= 0x576C {
        if v_pc >= 0x4000 && v_pc <= 0x4111 { crate::recomp::b_10_0::f_10_4000(g); return; }
        if v_pc >= 0x4114 && v_pc <= 0x4211 { crate::recomp::b_10_0::f_10_4114(g); return; }
        if v_pc >= 0x421A && v_pc <= 0x4341 { crate::recomp::b_10_0::f_10_421a(g); return; }
        if v_pc >= 0x4348 && v_pc <= 0x44B1 { crate::recomp::b_10_0::f_10_4348(g); return; }
        if v_pc >= 0x44B8 && v_pc <= 0x54A9 { crate::recomp::b_10_0::f_10_44b8(g); return; }
        if v_pc >= 0x54AC && v_pc <= 0x55B5 { crate::recomp::b_10_0::f_10_54ac(g); return; }
        if v_pc >= 0x55BC && v_pc <= 0x5691 { crate::recomp::b_10_0::f_10_55bc(g); return; }
        if v_pc >= 0x56A4 && v_pc <= 0x576C { crate::recomp::b_10_0::f_10_56a4(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x576F && v_pc <= 0x7760 {
        if v_pc >= 0x576F && v_pc <= 0x5851 { crate::recomp::b_10_1::f_10_576f(g); return; }
        if v_pc >= 0x5854 && v_pc <= 0x5967 { crate::recomp::b_10_1::f_10_5854(g); return; }
        if v_pc >= 0x596F && v_pc <= 0x5A7C { crate::recomp::b_10_1::f_10_596f(g); return; }
        if v_pc >= 0x5A7F && v_pc <= 0x5CC1 { crate::recomp::b_10_1::f_10_5a7f(g); return; }
        if v_pc >= 0x5CC3 && v_pc <= 0x5E19 { crate::recomp::b_10_1::f_10_5cc3(g); return; }
        if v_pc >= 0x5E1B && v_pc <= 0x5EE9 { crate::recomp::b_10_1::f_10_5e1b(g); return; }
        if v_pc >= 0x5EF1 && v_pc <= 0x7760 { crate::recomp::b_10_1::f_10_5ef1(g); return; }
        g.on_uncompiled();
        return;
    }
    g.on_uncompiled();
}
