// Static PC dispatcher for Pokemon Yellow ROM bank 0x3A.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x41E6 && v_pc <= 0x486D { crate::recomp::b_3a_0::f_3a_41e6(g); return; }
    if v_pc >= 0x4870 && v_pc <= 0x4935 { crate::recomp::b_3a_0::f_3a_4870(g); return; }
    if v_pc >= 0x4936 && v_pc <= 0x4AB8 { crate::recomp::b_3a_0::f_3a_4936(g); return; }
    if v_pc >= 0x4ABB && v_pc <= 0x4B55 { crate::recomp::b_3a_0::f_3a_4abb(g); return; }
    if v_pc >= 0x4B56 && v_pc <= 0x4C24 { crate::recomp::b_3a_0::f_3a_4b56(g); return; }
    if v_pc >= 0x4C27 && v_pc <= 0x4D26 { crate::recomp::b_3a_0::f_3a_4c27(g); return; }
    if v_pc >= 0x4D29 && v_pc <= 0x4F24 { crate::recomp::b_3a_0::f_3a_4d29(g); return; }
    if v_pc >= 0x4F27 && v_pc <= 0x5A3F { crate::recomp::b_3a_0::f_3a_4f27(g); return; }
    if v_pc >= 0x5A48 && v_pc <= 0x6415 { crate::recomp::b_3a_1::f_3a_5a48(g); return; }
    if v_pc >= 0x641E && v_pc <= 0x6A02 { crate::recomp::b_3a_1::f_3a_641e(g); return; }
    if v_pc >= 0x6A08 && v_pc <= 0x7DFF { crate::recomp::b_3a_1::f_3a_6a08(g); return; }
    g.on_uncompiled();
}
