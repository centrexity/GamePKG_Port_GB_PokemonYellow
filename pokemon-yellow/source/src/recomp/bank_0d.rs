// Static PC dispatcher for Pokemon Yellow ROM bank 0x0D.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x40EE && v_pc <= 0x75AB { crate::recomp::b_0d_0::f_0d_40ee(g); return; }
    if v_pc >= 0x75AE && v_pc <= 0x76B9 { crate::recomp::b_0d_0::f_0d_75ae(g); return; }
    if v_pc >= 0x76C0 && v_pc <= 0x7751 { crate::recomp::b_0d_0::f_0d_76c0(g); return; }
    if v_pc >= 0x7753 && v_pc <= 0x7802 { crate::recomp::b_0d_0::f_0d_7753(g); return; }
    if v_pc >= 0x7804 && v_pc <= 0x78D5 { crate::recomp::b_0d_0::f_0d_7804(g); return; }
    if v_pc >= 0x78E1 && v_pc <= 0x79F9 { crate::recomp::b_0d_0::f_0d_78e1(g); return; }
    if v_pc >= 0x79FC && v_pc <= 0x7B22 { crate::recomp::b_0d_0::f_0d_79fc(g); return; }
    if v_pc >= 0x7ED1 && v_pc <= 0x7F1C { crate::recomp::b_0d_0::f_0d_7ed1(g); return; }
    g.on_uncompiled();
}
