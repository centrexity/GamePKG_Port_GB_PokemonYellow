// Static PC dispatcher for Pokemon Yellow ROM bank 0x03.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x4000 && v_pc <= 0x546F {
        if v_pc >= 0x4000 && v_pc <= 0x4167 { crate::recomp::b_03_0::f_03_4000(g); return; }
        if v_pc >= 0x4173 && v_pc <= 0x42E8 { crate::recomp::b_03_0::f_03_4173(g); return; }
        if v_pc >= 0x42EC && v_pc <= 0x43D0 { crate::recomp::b_03_0::f_03_42ec(g); return; }
        if v_pc >= 0x43D3 && v_pc <= 0x44AF { crate::recomp::b_03_0::f_03_43d3(g); return; }
        if v_pc >= 0x44B2 && v_pc <= 0x45CE { crate::recomp::b_03_0::f_03_44b2(g); return; }
        if v_pc >= 0x45CF && v_pc <= 0x4645 { crate::recomp::b_03_0::f_03_45cf(g); return; }
        if v_pc >= 0x4646 && v_pc <= 0x4B77 { crate::recomp::b_03_0::f_03_4646(g); return; }
        if v_pc >= 0x4B81 && v_pc <= 0x546F { crate::recomp::b_03_0::f_03_4b81(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x5471 && v_pc <= 0x5DFD {
        if v_pc >= 0x5471 && v_pc <= 0x556E { crate::recomp::b_03_1::f_03_5471(g); return; }
        if v_pc >= 0x5581 && v_pc <= 0x56CF { crate::recomp::b_03_1::f_03_5581(g); return; }
        if v_pc >= 0x56D7 && v_pc <= 0x57B4 { crate::recomp::b_03_1::f_03_56d7(g); return; }
        if v_pc >= 0x57CB && v_pc <= 0x58F8 { crate::recomp::b_03_1::f_03_57cb(g); return; }
        if v_pc >= 0x5904 && v_pc <= 0x5A1F { crate::recomp::b_03_1::f_03_5904(g); return; }
        if v_pc >= 0x5A2A && v_pc <= 0x5B84 { crate::recomp::b_03_1::f_03_5a2a(g); return; }
        if v_pc >= 0x5B8B && v_pc <= 0x5C6A { crate::recomp::b_03_1::f_03_5b8b(g); return; }
        if v_pc >= 0x5C71 && v_pc <= 0x5DFD { crate::recomp::b_03_1::f_03_5c71(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x5E1A && v_pc <= 0x65FB {
        if v_pc >= 0x5E1A && v_pc <= 0x5F42 { crate::recomp::b_03_2::f_03_5e1a(g); return; }
        if v_pc >= 0x5F49 && v_pc <= 0x6034 { crate::recomp::b_03_2::f_03_5f49(g); return; }
        if v_pc >= 0x6040 && v_pc <= 0x6125 { crate::recomp::b_03_2::f_03_6040(g); return; }
        if v_pc >= 0x6130 && v_pc <= 0x6201 { crate::recomp::b_03_2::f_03_6130(g); return; }
        if v_pc >= 0x620D && v_pc <= 0x62E1 { crate::recomp::b_03_2::f_03_620d(g); return; }
        if v_pc >= 0x62E8 && v_pc <= 0x63CE { crate::recomp::b_03_2::f_03_62e8(g); return; }
        if v_pc >= 0x63DA && v_pc <= 0x64CD { crate::recomp::b_03_2::f_03_63da(g); return; }
        if v_pc >= 0x64D0 && v_pc <= 0x65FB { crate::recomp::b_03_2::f_03_64d0(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x660C && v_pc <= 0x72ED {
        if v_pc >= 0x660C && v_pc <= 0x6727 { crate::recomp::b_03_3::f_03_660c(g); return; }
        if v_pc >= 0x6732 && v_pc <= 0x6863 { crate::recomp::b_03_3::f_03_6732(g); return; }
        if v_pc >= 0x6869 && v_pc <= 0x6D6F { crate::recomp::b_03_3::f_03_6869(g); return; }
        if v_pc >= 0x6D8C && v_pc <= 0x6E74 { crate::recomp::b_03_3::f_03_6d8c(g); return; }
        if v_pc >= 0x6E7F && v_pc <= 0x6F73 { crate::recomp::b_03_3::f_03_6e7f(g); return; }
        if v_pc >= 0x6F79 && v_pc <= 0x7088 { crate::recomp::b_03_3::f_03_6f79(g); return; }
        if v_pc >= 0x708F && v_pc <= 0x716B { crate::recomp::b_03_3::f_03_708f(g); return; }
        if v_pc >= 0x716E && v_pc <= 0x72ED { crate::recomp::b_03_3::f_03_716e(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x72F7 && v_pc <= 0x7A0F {
        if v_pc >= 0x72F7 && v_pc <= 0x740A { crate::recomp::b_03_4::f_03_72f7(g); return; }
        if v_pc >= 0x7411 && v_pc <= 0x7503 { crate::recomp::b_03_4::f_03_7411(g); return; }
        if v_pc >= 0x7506 && v_pc <= 0x761A { crate::recomp::b_03_4::f_03_7506(g); return; }
        if v_pc >= 0x7623 && v_pc <= 0x7701 { crate::recomp::b_03_4::f_03_7623(g); return; }
        if v_pc >= 0x7707 && v_pc <= 0x77EC { crate::recomp::b_03_4::f_03_7707(g); return; }
        if v_pc >= 0x77F7 && v_pc <= 0x78F0 { crate::recomp::b_03_4::f_03_77f7(g); return; }
        if v_pc >= 0x78FC && v_pc <= 0x79BB { crate::recomp::b_03_4::f_03_78fc(g); return; }
        if v_pc >= 0x79BE && v_pc <= 0x7A0F { crate::recomp::b_03_4::f_03_79be(g); return; }
        g.on_uncompiled();
        return;
    }
    g.on_uncompiled();
}
