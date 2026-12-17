// Static PC dispatcher for Pokemon Yellow ROM bank 0x1F.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x41CC && v_pc <= 0x517F { crate::recomp::b_1f_0::f_1f_41cc(g); return; }
    if v_pc >= 0x5181 && v_pc <= 0x521F { crate::recomp::b_1f_0::f_1f_5181(g); return; }
    g.on_uncompiled();
}
