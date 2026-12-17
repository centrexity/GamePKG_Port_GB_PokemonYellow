// Static PC dispatcher for Pokemon Yellow ROM bank 0x15.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x47CC && v_pc <= 0x5307 { crate::recomp::b_15_0::f_15_47cc(g); return; }
    if v_pc >= 0x531A && v_pc <= 0x5484 { crate::recomp::b_15_0::f_15_531a(g); return; }
    if v_pc >= 0x548C && v_pc <= 0x56C6 { crate::recomp::b_15_0::f_15_548c(g); return; }
    if v_pc >= 0x56D0 && v_pc <= 0x59C0 { crate::recomp::b_15_0::f_15_56d0(g); return; }
    if v_pc >= 0x59C6 && v_pc <= 0x5CA5 { crate::recomp::b_15_0::f_15_59c6(g); return; }
    if v_pc >= 0x5CAB && v_pc <= 0x5F8E { crate::recomp::b_15_0::f_15_5cab(g); return; }
    if v_pc >= 0x5F92 && v_pc <= 0x619F { crate::recomp::b_15_0::f_15_5f92(g); return; }
    if v_pc >= 0x61A4 && v_pc <= 0x632F { crate::recomp::b_15_0::f_15_61a4(g); return; }
    if v_pc >= 0x633B && v_pc <= 0x64D3 { crate::recomp::b_15_1::f_15_633b(g); return; }
    if v_pc >= 0x64D5 && v_pc <= 0x6717 { crate::recomp::b_15_1::f_15_64d5(g); return; }
    if v_pc >= 0x671A && v_pc <= 0x68CA { crate::recomp::b_15_1::f_15_671a(g); return; }
    if v_pc >= 0x68D2 && v_pc <= 0x6993 { crate::recomp::b_15_1::f_15_68d2(g); return; }
    g.on_uncompiled();
}
