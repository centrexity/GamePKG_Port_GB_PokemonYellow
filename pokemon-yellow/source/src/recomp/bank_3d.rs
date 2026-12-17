// Static PC dispatcher for Pokemon Yellow ROM bank 0x3D.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x4000 && v_pc <= 0x5641 {
        if v_pc >= 0x4000 && v_pc <= 0x40B5 { crate::recomp::b_3d_0::f_3d_4000(g); return; }
        if v_pc >= 0x40C3 && v_pc <= 0x4201 { crate::recomp::b_3d_0::f_3d_40c3(g); return; }
        if v_pc >= 0x4206 && v_pc <= 0x42C2 { crate::recomp::b_3d_0::f_3d_4206(g); return; }
        if v_pc >= 0x42C7 && v_pc <= 0x4384 { crate::recomp::b_3d_0::f_3d_42c7(g); return; }
        if v_pc >= 0x453F && v_pc <= 0x5377 { crate::recomp::b_3d_0::f_3d_453f(g); return; }
        if v_pc >= 0x537A && v_pc <= 0x5476 { crate::recomp::b_3d_0::f_3d_537a(g); return; }
        if v_pc >= 0x547C && v_pc <= 0x5545 { crate::recomp::b_3d_0::f_3d_547c(g); return; }
        if v_pc >= 0x554B && v_pc <= 0x5641 { crate::recomp::b_3d_0::f_3d_554b(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x5647 && v_pc <= 0x646E {
        if v_pc >= 0x5647 && v_pc <= 0x5830 { crate::recomp::b_3d_1::f_3d_5647(g); return; }
        if v_pc >= 0x5839 && v_pc <= 0x5948 { crate::recomp::b_3d_1::f_3d_5839(g); return; }
        if v_pc >= 0x594F && v_pc <= 0x5B25 { crate::recomp::b_3d_1::f_3d_594f(g); return; }
        if v_pc >= 0x5B2D && v_pc <= 0x5EB3 { crate::recomp::b_3d_1::f_3d_5b2d(g); return; }
        if v_pc >= 0x5EB9 && v_pc <= 0x60EB { crate::recomp::b_3d_1::f_3d_5eb9(g); return; }
        if v_pc >= 0x60F0 && v_pc <= 0x6213 { crate::recomp::b_3d_1::f_3d_60f0(g); return; }
        if v_pc >= 0x6219 && v_pc <= 0x633D { crate::recomp::b_3d_1::f_3d_6219(g); return; }
        if v_pc >= 0x6343 && v_pc <= 0x646E { crate::recomp::b_3d_1::f_3d_6343(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x6473 && v_pc <= 0x7D6A {
        if v_pc >= 0x6473 && v_pc <= 0x65A5 { crate::recomp::b_3d_2::f_3d_6473(g); return; }
        if v_pc >= 0x65AA && v_pc <= 0x6743 { crate::recomp::b_3d_2::f_3d_65aa(g); return; }
        if v_pc >= 0x674C && v_pc <= 0x7D6A { crate::recomp::b_3d_2::f_3d_674c(g); return; }
        g.on_uncompiled();
        return;
    }
    g.on_uncompiled();
}
