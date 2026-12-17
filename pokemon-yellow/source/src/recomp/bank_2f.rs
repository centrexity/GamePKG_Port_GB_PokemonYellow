// Static PC dispatcher for Pokemon Yellow ROM bank 0x2F.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x7450 && v_pc <= 0x7584 { crate::recomp::b_2f_0::f_2f_7450(g); return; }
    g.on_uncompiled();
}
