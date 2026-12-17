// Static PC dispatcher for Pokemon Yellow ROM bank 0x02.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x5064 && v_pc <= 0x5128 { crate::recomp::b_02_0::f_02_5064(g); return; }
    if v_pc >= 0x5129 && v_pc <= 0x520B { crate::recomp::b_02_0::f_02_5129(g); return; }
    if v_pc >= 0x520E && v_pc <= 0x531B { crate::recomp::b_02_0::f_02_520e(g); return; }
    if v_pc >= 0x531E && v_pc <= 0x541D { crate::recomp::b_02_0::f_02_531e(g); return; }
    if v_pc >= 0x5421 && v_pc <= 0x5509 { crate::recomp::b_02_0::f_02_5421(g); return; }
    if v_pc >= 0x5511 && v_pc <= 0x55EF { crate::recomp::b_02_0::f_02_5511(g); return; }
    if v_pc >= 0x55F4 && v_pc <= 0x56BE { crate::recomp::b_02_0::f_02_55f4(g); return; }
    if v_pc >= 0x56C1 && v_pc <= 0x581F { crate::recomp::b_02_0::f_02_56c1(g); return; }
    if v_pc >= 0x5821 && v_pc <= 0x5907 { crate::recomp::b_02_1::f_02_5821(g); return; }
    if v_pc >= 0x590D && v_pc <= 0x5E3F { crate::recomp::b_02_1::f_02_590d(g); return; }
    g.on_uncompiled();
}
