// Static PC dispatcher for Pokemon Yellow ROM bank 0x1D.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x405C && v_pc <= 0x507E {
        if v_pc >= 0x405C && v_pc <= 0x42B2 { crate::recomp::b_1d_0::f_1d_405c(g); return; }
        if v_pc >= 0x42B5 && v_pc <= 0x4408 { crate::recomp::b_1d_0::f_1d_42b5(g); return; }
        if v_pc >= 0x440E && v_pc <= 0x47BD { crate::recomp::b_1d_0::f_1d_440e(g); return; }
        if v_pc >= 0x47CA && v_pc <= 0x4A6E { crate::recomp::b_1d_0::f_1d_47ca(g); return; }
        if v_pc >= 0x4A7D && v_pc <= 0x4B7A { crate::recomp::b_1d_0::f_1d_4a7d(g); return; }
        if v_pc >= 0x4B80 && v_pc <= 0x4D19 { crate::recomp::b_1d_0::f_1d_4b80(g); return; }
        if v_pc >= 0x4D26 && v_pc <= 0x4F88 { crate::recomp::b_1d_0::f_1d_4d26(g); return; }
        if v_pc >= 0x4F8B && v_pc <= 0x507E { crate::recomp::b_1d_0::f_1d_4f8b(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x5085 && v_pc <= 0x6119 {
        if v_pc >= 0x5085 && v_pc <= 0x51AE { crate::recomp::b_1d_1::f_1d_5085(g); return; }
        if v_pc >= 0x51C1 && v_pc <= 0x529D { crate::recomp::b_1d_1::f_1d_51c1(g); return; }
        if v_pc >= 0x52A0 && v_pc <= 0x551D { crate::recomp::b_1d_1::f_1d_52a0(g); return; }
        if v_pc >= 0x5523 && v_pc <= 0x56C4 { crate::recomp::b_1d_1::f_1d_5523(g); return; }
        if v_pc >= 0x56CC && v_pc <= 0x586C { crate::recomp::b_1d_1::f_1d_56cc(g); return; }
        if v_pc >= 0x5873 && v_pc <= 0x5A01 { crate::recomp::b_1d_1::f_1d_5873(g); return; }
        if v_pc >= 0x5A0D && v_pc <= 0x5F20 { crate::recomp::b_1d_1::f_1d_5a0d(g); return; }
        if v_pc >= 0x5F2F && v_pc <= 0x6119 { crate::recomp::b_1d_1::f_1d_5f2f(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x611B && v_pc <= 0x7035 {
        if v_pc >= 0x611B && v_pc <= 0x7035 { crate::recomp::b_1d_2::f_1d_611b(g); return; }
        g.on_uncompiled();
        return;
    }
    g.on_uncompiled();
}
