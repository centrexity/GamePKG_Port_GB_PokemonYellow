// Static PC dispatcher for Pokemon Yellow ROM bank 0x12.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x40EB && v_pc <= 0x4ED8 {
        if v_pc >= 0x40EB && v_pc <= 0x4394 { crate::recomp::b_12_0::f_12_40eb(g); return; }
        if v_pc >= 0x439A && v_pc <= 0x450B { crate::recomp::b_12_0::f_12_439a(g); return; }
        if v_pc >= 0x4516 && v_pc <= 0x46FE { crate::recomp::b_12_0::f_12_4516(g); return; }
        if v_pc >= 0x4702 && v_pc <= 0x47E6 { crate::recomp::b_12_0::f_12_4702(g); return; }
        if v_pc >= 0x47EA && v_pc <= 0x4A72 { crate::recomp::b_12_0::f_12_47ea(g); return; }
        if v_pc >= 0x4A99 && v_pc <= 0x4C66 { crate::recomp::b_12_0::f_12_4a99(g); return; }
        if v_pc >= 0x4C6E && v_pc <= 0x4DB2 { crate::recomp::b_12_0::f_12_4c6e(g); return; }
        if v_pc >= 0x4DB7 && v_pc <= 0x4ED8 { crate::recomp::b_12_0::f_12_4db7(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x4EE0 && v_pc <= 0x64FE {
        if v_pc >= 0x4EE0 && v_pc <= 0x52DD { crate::recomp::b_12_1::f_12_4ee0(g); return; }
        if v_pc >= 0x52E7 && v_pc <= 0x5530 { crate::recomp::b_12_1::f_12_52e7(g); return; }
        if v_pc >= 0x5549 && v_pc <= 0x56D8 { crate::recomp::b_12_1::f_12_5549(g); return; }
        if v_pc >= 0x56DD && v_pc <= 0x58AC { crate::recomp::b_12_1::f_12_56dd(g); return; }
        if v_pc >= 0x58AE && v_pc <= 0x6045 { crate::recomp::b_12_1::f_12_58ae(g); return; }
        if v_pc >= 0x604D && v_pc <= 0x64DB { crate::recomp::b_12_1::f_12_604d(g); return; }
        if v_pc >= 0x64E1 && v_pc <= 0x64FE { crate::recomp::b_12_1::f_12_64e1(g); return; }
        g.on_uncompiled();
        return;
    }
    g.on_uncompiled();
}
