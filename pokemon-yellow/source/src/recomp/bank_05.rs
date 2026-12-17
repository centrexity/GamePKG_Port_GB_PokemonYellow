// Static PC dispatcher for Pokemon Yellow ROM bank 0x05.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x4000 && v_pc <= 0x40AF { crate::recomp::b_05_0::f_05_4000(g); return; }
    if v_pc >= 0x40B3 && v_pc <= 0x4179 { crate::recomp::b_05_0::f_05_40b3(g); return; }
    if v_pc >= 0x4181 && v_pc <= 0x49BB { crate::recomp::b_05_0::f_05_4181(g); return; }
    if v_pc >= 0x49BE && v_pc <= 0x7C80 { crate::recomp::b_05_0::f_05_49be(g); return; }
    if v_pc >= 0x7C85 && v_pc <= 0x7DD3 { crate::recomp::b_05_0::f_05_7c85(g); return; }
    g.on_uncompiled();
}
