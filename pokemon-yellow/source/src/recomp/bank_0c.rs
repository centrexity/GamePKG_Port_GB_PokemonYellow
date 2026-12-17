// Static PC dispatcher for Pokemon Yellow ROM bank 0x0C.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x4337 && v_pc <= 0x539D { crate::recomp::b_0c_0::f_0c_4337(g); return; }
    g.on_uncompiled();
}
