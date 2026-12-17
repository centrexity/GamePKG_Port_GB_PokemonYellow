// Static PC dispatcher for Pokemon Yellow ROM bank 0x0B.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x430A && v_pc <= 0x6526 { crate::recomp::b_0b_0::f_0b_430a(g); return; }
    if v_pc >= 0x652B && v_pc <= 0x7D9A { crate::recomp::b_0b_0::f_0b_652b(g); return; }
    if v_pc >= 0x7D9C && v_pc <= 0x7E22 { crate::recomp::b_0b_0::f_0b_7d9c(g); return; }
    g.on_uncompiled();
}
