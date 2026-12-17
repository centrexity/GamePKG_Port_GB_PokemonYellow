// Static PC dispatcher for Pokemon Yellow ROM bank 0x09.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x41CF && v_pc <= 0x7E18 { crate::recomp::b_09_0::f_09_41cf(g); return; }
    g.on_uncompiled();
}
