// Static PC dispatcher for Pokemon Yellow ROM bank 0x17.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x40B0 && v_pc <= 0x50A6 {
        if v_pc >= 0x40B0 && v_pc <= 0x4270 { crate::recomp::b_17_0::f_17_40b0(g); return; }
        if v_pc >= 0x427C && v_pc <= 0x43E3 { crate::recomp::b_17_0::f_17_427c(g); return; }
        if v_pc >= 0x43E9 && v_pc <= 0x4650 { crate::recomp::b_17_0::f_17_43e9(g); return; }
        if v_pc >= 0x4653 && v_pc <= 0x4963 { crate::recomp::b_17_0::f_17_4653(g); return; }
        if v_pc >= 0x496A && v_pc <= 0x4AE7 { crate::recomp::b_17_0::f_17_496a(g); return; }
        if v_pc >= 0x4B67 && v_pc <= 0x4DB2 { crate::recomp::b_17_0::f_17_4b67(g); return; }
        if v_pc >= 0x4DB8 && v_pc <= 0x4F65 { crate::recomp::b_17_0::f_17_4db8(g); return; }
        if v_pc >= 0x4F6E && v_pc <= 0x50A6 { crate::recomp::b_17_0::f_17_4f6e(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x50AC && v_pc <= 0x5EC5 {
        if v_pc >= 0x50AC && v_pc <= 0x5637 { crate::recomp::b_17_1::f_17_50ac(g); return; }
        if v_pc >= 0x5674 && v_pc <= 0x57C4 { crate::recomp::b_17_1::f_17_5674(g); return; }
        if v_pc >= 0x57CB && v_pc <= 0x5AD9 { crate::recomp::b_17_1::f_17_57cb(g); return; }
        if v_pc >= 0x5ADE && v_pc <= 0x5B96 { crate::recomp::b_17_1::f_17_5ade(g); return; }
        if v_pc >= 0x5BA4 && v_pc <= 0x5C74 { crate::recomp::b_17_1::f_17_5ba4(g); return; }
        if v_pc >= 0x5C77 && v_pc <= 0x5EC5 { crate::recomp::b_17_1::f_17_5c77(g); return; }
        g.on_uncompiled();
        return;
    }
    g.on_uncompiled();
}
