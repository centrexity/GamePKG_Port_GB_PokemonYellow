// Static PC dispatcher for Pokemon Yellow ROM bank 0x08.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x41CF && v_pc <= 0x57FA { crate::recomp::b_08_0::f_08_41cf(g); return; }
    if v_pc >= 0x57FD && v_pc <= 0x5938 { crate::recomp::b_08_0::f_08_57fd(g); return; }
    if v_pc >= 0x593C && v_pc <= 0x5A60 { crate::recomp::b_08_0::f_08_593c(g); return; }
    if v_pc >= 0x5A66 && v_pc <= 0x5B99 { crate::recomp::b_08_0::f_08_5a66(g); return; }
    g.on_uncompiled();
}
