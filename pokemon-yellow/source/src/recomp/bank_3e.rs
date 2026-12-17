// Static PC dispatcher for Pokemon Yellow ROM bank 0x3E.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x582D && v_pc <= 0x5969 { crate::recomp::b_3e_0::f_3e_582d(g); return; }
    if v_pc >= 0x596A && v_pc <= 0x5A38 { crate::recomp::b_3e_0::f_3e_596a(g); return; }
    if v_pc >= 0x5A3B && v_pc <= 0x5AD8 { crate::recomp::b_3e_0::f_3e_5a3b(g); return; }
    if v_pc >= 0x5ADB && v_pc <= 0x5CAC { crate::recomp::b_3e_0::f_3e_5adb(g); return; }
    if v_pc >= 0x5CAF && v_pc <= 0x5D86 { crate::recomp::b_3e_0::f_3e_5caf(g); return; }
    if v_pc >= 0x5D89 && v_pc <= 0x5E80 { crate::recomp::b_3e_0::f_3e_5d89(g); return; }
    if v_pc >= 0x5E8A && v_pc <= 0x5FB5 { crate::recomp::b_3e_0::f_3e_5e8a(g); return; }
    if v_pc >= 0x5FBC && v_pc <= 0x6103 { crate::recomp::b_3e_0::f_3e_5fbc(g); return; }
    if v_pc >= 0x610A && v_pc <= 0x7BFD { crate::recomp::b_3e_1::f_3e_610a(g); return; }
    if v_pc >= 0x7BFE && v_pc <= 0x7D43 { crate::recomp::b_3e_1::f_3e_7bfe(g); return; }
    if v_pc >= 0x7D61 && v_pc <= 0x7D61 { crate::recomp::b_3e_1::f_3e_7d61(g); return; }
    g.on_uncompiled();
}
