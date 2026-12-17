// Static PC dispatcher for Pokemon Yellow ROM bank 0x0A.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x7A52 && v_pc <= 0x7DFD { crate::recomp::b_0a_0::f_0a_7a52(g); return; }
    g.on_uncompiled();
}
