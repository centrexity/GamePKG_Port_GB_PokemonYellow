// Static PC dispatcher for Pokemon Yellow ROM bank 0x11.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x410B && v_pc <= 0x4381 { crate::recomp::b_11_0::f_11_410b(g); return; }
    if v_pc >= 0x4387 && v_pc <= 0x48DF { crate::recomp::b_11_0::f_11_4387(g); return; }
    if v_pc >= 0x48E1 && v_pc <= 0x4D1E { crate::recomp::b_11_0::f_11_48e1(g); return; }
    if v_pc >= 0x4D24 && v_pc <= 0x581A { crate::recomp::b_11_0::f_11_4d24(g); return; }
    if v_pc >= 0x5964 && v_pc <= 0x5F41 { crate::recomp::b_11_0::f_11_5964(g); return; }
    if v_pc >= 0x5F7E && v_pc <= 0x6597 { crate::recomp::b_11_0::f_11_5f7e(g); return; }
    if v_pc >= 0x65A1 && v_pc <= 0x68AD { crate::recomp::b_11_0::f_11_65a1(g); return; }
    if v_pc >= 0x68B3 && v_pc <= 0x6ABB { crate::recomp::b_11_0::f_11_68b3(g); return; }
    if v_pc >= 0x6AD2 && v_pc <= 0x6C01 { crate::recomp::b_11_1::f_11_6ad2(g); return; }
    g.on_uncompiled();
}
