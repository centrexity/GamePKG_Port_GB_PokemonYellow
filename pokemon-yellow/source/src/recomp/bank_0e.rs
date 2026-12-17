// Static PC dispatcher for Pokemon Yellow ROM bank 0x0E.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x40CC && v_pc <= 0x5B12 {
        if v_pc >= 0x40CC && v_pc <= 0x4166 { crate::recomp::b_0e_0::f_0e_40cc(g); return; }
        if v_pc >= 0x4167 && v_pc <= 0x424B { crate::recomp::b_0e_0::f_0e_4167(g); return; }
        if v_pc >= 0x4251 && v_pc <= 0x42F3 { crate::recomp::b_0e_0::f_0e_4251(g); return; }
        if v_pc >= 0x42F9 && v_pc <= 0x4D56 { crate::recomp::b_0e_0::f_0e_42f9(g); return; }
        if v_pc >= 0x4D69 && v_pc <= 0x4F3E { crate::recomp::b_0e_0::f_0e_4d69(g); return; }
        if v_pc >= 0x4F5F && v_pc <= 0x56AE { crate::recomp::b_0e_0::f_0e_4f5f(g); return; }
        if v_pc >= 0x56B8 && v_pc <= 0x5778 { crate::recomp::b_0e_0::f_0e_56b8(g); return; }
        if v_pc >= 0x577A && v_pc <= 0x5B12 { crate::recomp::b_0e_0::f_0e_577a(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x5B23 && v_pc <= 0x703D {
        if v_pc >= 0x5B23 && v_pc <= 0x5C28 { crate::recomp::b_0e_1::f_0e_5b23(g); return; }
        if v_pc >= 0x5C2A && v_pc <= 0x66B2 { crate::recomp::b_0e_1::f_0e_5c2a(g); return; }
        if v_pc >= 0x66B5 && v_pc <= 0x6720 { crate::recomp::b_0e_1::f_0e_66b5(g); return; }
        if v_pc >= 0x6725 && v_pc <= 0x684E { crate::recomp::b_0e_1::f_0e_6725(g); return; }
        if v_pc >= 0x6865 && v_pc <= 0x6974 { crate::recomp::b_0e_1::f_0e_6865(g); return; }
        if v_pc >= 0x6977 && v_pc <= 0x6DE4 { crate::recomp::b_0e_1::f_0e_6977(g); return; }
        if v_pc >= 0x6DF4 && v_pc <= 0x6F1D { crate::recomp::b_0e_1::f_0e_6df4(g); return; }
        if v_pc >= 0x6F29 && v_pc <= 0x703D { crate::recomp::b_0e_1::f_0e_6f29(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x7047 && v_pc <= 0x7F03 {
        if v_pc >= 0x7047 && v_pc <= 0x7184 { crate::recomp::b_0e_2::f_0e_7047(g); return; }
        if v_pc >= 0x718A && v_pc <= 0x7F03 { crate::recomp::b_0e_2::f_0e_718a(g); return; }
        g.on_uncompiled();
        return;
    }
    g.on_uncompiled();
}
