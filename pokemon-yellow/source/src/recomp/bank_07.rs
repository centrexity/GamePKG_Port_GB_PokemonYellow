// Static PC dispatcher for Pokemon Yellow ROM bank 0x07.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x421E && v_pc <= 0x4C80 {
        if v_pc >= 0x421E && v_pc <= 0x439A { crate::recomp::b_07_0::f_07_421e(g); return; }
        if v_pc >= 0x43AC && v_pc <= 0x44FB { crate::recomp::b_07_0::f_07_43ac(g); return; }
        if v_pc >= 0x4506 && v_pc <= 0x463B { crate::recomp::b_07_0::f_07_4506(g); return; }
        if v_pc >= 0x4651 && v_pc <= 0x4756 { crate::recomp::b_07_0::f_07_4651(g); return; }
        if v_pc >= 0x475E && v_pc <= 0x4860 { crate::recomp::b_07_0::f_07_475e(g); return; }
        if v_pc >= 0x4866 && v_pc <= 0x49C3 { crate::recomp::b_07_0::f_07_4866(g); return; }
        if v_pc >= 0x49CA && v_pc <= 0x4ABF { crate::recomp::b_07_0::f_07_49ca(g); return; }
        if v_pc >= 0x4AC8 && v_pc <= 0x4C80 { crate::recomp::b_07_0::f_07_4ac8(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x4C89 && v_pc <= 0x5981 {
        if v_pc >= 0x4C89 && v_pc <= 0x4E53 { crate::recomp::b_07_1::f_07_4c89(g); return; }
        if v_pc >= 0x4E92 && v_pc <= 0x5044 { crate::recomp::b_07_1::f_07_4e92(g); return; }
        if v_pc >= 0x5047 && v_pc <= 0x51C8 { crate::recomp::b_07_1::f_07_5047(g); return; }
        if v_pc >= 0x51CE && v_pc <= 0x5328 { crate::recomp::b_07_1::f_07_51ce(g); return; }
        if v_pc >= 0x5334 && v_pc <= 0x545D { crate::recomp::b_07_1::f_07_5334(g); return; }
        if v_pc >= 0x5464 && v_pc <= 0x5584 { crate::recomp::b_07_1::f_07_5464(g); return; }
        if v_pc >= 0x558A && v_pc <= 0x580E { crate::recomp::b_07_1::f_07_558a(g); return; }
        if v_pc >= 0x583D && v_pc <= 0x5981 { crate::recomp::b_07_1::f_07_583d(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x5984 && v_pc <= 0x6692 {
        if v_pc >= 0x5984 && v_pc <= 0x5B3B { crate::recomp::b_07_2::f_07_5984(g); return; }
        if v_pc >= 0x5B40 && v_pc <= 0x5FA2 { crate::recomp::b_07_2::f_07_5b40(g); return; }
        if v_pc >= 0x5FA4 && v_pc <= 0x60DC { crate::recomp::b_07_2::f_07_5fa4(g); return; }
        if v_pc >= 0x60DD && v_pc <= 0x621C { crate::recomp::b_07_2::f_07_60dd(g); return; }
        if v_pc >= 0x6221 && v_pc <= 0x63A2 { crate::recomp::b_07_2::f_07_6221(g); return; }
        if v_pc >= 0x63AF && v_pc <= 0x6597 { crate::recomp::b_07_2::f_07_63af(g); return; }
        if v_pc >= 0x659C && v_pc <= 0x6692 { crate::recomp::b_07_2::f_07_659c(g); return; }
        g.on_uncompiled();
        return;
    }
    g.on_uncompiled();
}
