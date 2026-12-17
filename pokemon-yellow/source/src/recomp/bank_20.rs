// Static PC dispatcher for Pokemon Yellow ROM bank 0x20.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x6BD4 && v_pc <= 0x6CE6 { crate::recomp::b_20_0::f_20_6bd4(g); return; }
    g.on_uncompiled();
}
