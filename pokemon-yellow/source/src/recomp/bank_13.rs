// Static PC dispatcher for Pokemon Yellow ROM bank 0x13.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x7E85 && v_pc <= 0x7EF2 { crate::recomp::b_13_0::f_13_7e85(g); return; }
    g.on_uncompiled();
}
