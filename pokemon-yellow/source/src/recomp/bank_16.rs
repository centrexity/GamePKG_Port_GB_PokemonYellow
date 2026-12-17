// Static PC dispatcher for Pokemon Yellow ROM bank 0x16.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x4D99 && v_pc <= 0x4EFE { crate::recomp::b_16_0::f_16_4d99(g); return; }
    if v_pc >= 0x4F00 && v_pc <= 0x5151 { crate::recomp::b_16_0::f_16_4f00(g); return; }
    if v_pc >= 0x5157 && v_pc <= 0x53F5 { crate::recomp::b_16_0::f_16_5157(g); return; }
    if v_pc >= 0x53FB && v_pc <= 0x56FB { crate::recomp::b_16_0::f_16_53fb(g); return; }
    if v_pc >= 0x5701 && v_pc <= 0x5919 { crate::recomp::b_16_0::f_16_5701(g); return; }
    if v_pc >= 0x591F && v_pc <= 0x5AAF { crate::recomp::b_16_0::f_16_591f(g); return; }
    if v_pc >= 0x5AB3 && v_pc <= 0x5B7D { crate::recomp::b_16_0::f_16_5ab3(g); return; }
    if v_pc >= 0x5B83 && v_pc <= 0x5CCC { crate::recomp::b_16_0::f_16_5b83(g); return; }
    if v_pc >= 0x5CDE && v_pc <= 0x5F24 { crate::recomp::b_16_1::f_16_5cde(g); return; }
    if v_pc >= 0x5F32 && v_pc <= 0x624C { crate::recomp::b_16_1::f_16_5f32(g); return; }
    if v_pc >= 0x624F && v_pc <= 0x6542 { crate::recomp::b_16_1::f_16_624f(g); return; }
    if v_pc >= 0x6547 && v_pc <= 0x654A { crate::recomp::b_16_1::f_16_6547(g); return; }
    g.on_uncompiled();
}
