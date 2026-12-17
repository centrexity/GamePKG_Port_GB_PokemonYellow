// Static PC dispatcher for Pokemon Yellow ROM bank 0x18.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x442C && v_pc <= 0x46BB { crate::recomp::b_18_0::f_18_442c(g); return; }
    if v_pc >= 0x46BE && v_pc <= 0x4BE8 { crate::recomp::b_18_0::f_18_46be(g); return; }
    if v_pc >= 0x4BEE && v_pc <= 0x4DFA { crate::recomp::b_18_0::f_18_4bee(g); return; }
    if v_pc >= 0x4DFF && v_pc <= 0x4F3B { crate::recomp::b_18_0::f_18_4dff(g); return; }
    if v_pc >= 0x4F3F && v_pc <= 0x50EC { crate::recomp::b_18_0::f_18_4f3f(g); return; }
    if v_pc >= 0x50F9 && v_pc <= 0x548A { crate::recomp::b_18_0::f_18_50f9(g); return; }
    if v_pc >= 0x548D && v_pc <= 0x5827 { crate::recomp::b_18_0::f_18_548d(g); return; }
    if v_pc >= 0x582C && v_pc <= 0x5A24 { crate::recomp::b_18_0::f_18_582c(g); return; }
    if v_pc >= 0x5A2C && v_pc <= 0x5F3D { crate::recomp::b_18_1::f_18_5a2c(g); return; }
    if v_pc >= 0x5F61 && v_pc <= 0x6500 { crate::recomp::b_18_1::f_18_5f61(g); return; }
    if v_pc >= 0x6506 && v_pc <= 0x66F7 { crate::recomp::b_18_1::f_18_6506(g); return; }
    g.on_uncompiled();
}
