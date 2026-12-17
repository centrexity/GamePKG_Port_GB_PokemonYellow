// Static PC dispatcher for Pokemon Yellow ROM bank 0x1C.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x4000 && v_pc <= 0x4974 {
        if v_pc >= 0x4000 && v_pc <= 0x40E8 { crate::recomp::b_1c_0::f_1c_4000(g); return; }
        if v_pc >= 0x40EB && v_pc <= 0x4266 { crate::recomp::b_1c_0::f_1c_40eb(g); return; }
        if v_pc >= 0x4271 && v_pc <= 0x436C { crate::recomp::b_1c_0::f_1c_4271(g); return; }
        if v_pc >= 0x437A && v_pc <= 0x44C7 { crate::recomp::b_1c_0::f_1c_437a(g); return; }
        if v_pc >= 0x44CC && v_pc <= 0x45CA { crate::recomp::b_1c_0::f_1c_44cc(g); return; }
        if v_pc >= 0x45CE && v_pc <= 0x470C { crate::recomp::b_1c_0::f_1c_45ce(g); return; }
        if v_pc >= 0x471A && v_pc <= 0x4848 { crate::recomp::b_1c_0::f_1c_471a(g); return; }
        if v_pc >= 0x484D && v_pc <= 0x4974 { crate::recomp::b_1c_0::f_1c_484d(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x4979 && v_pc <= 0x5176 {
        if v_pc >= 0x4979 && v_pc <= 0x4A74 { crate::recomp::b_1c_1::f_1c_4979(g); return; }
        if v_pc >= 0x4A7C && v_pc <= 0x4B45 { crate::recomp::b_1c_1::f_1c_4a7c(g); return; }
        if v_pc >= 0x4B4C && v_pc <= 0x4C13 { crate::recomp::b_1c_1::f_1c_4b4c(g); return; }
        if v_pc >= 0x4C1F && v_pc <= 0x4D0A { crate::recomp::b_1c_1::f_1c_4c1f(g); return; }
        if v_pc >= 0x4D0D && v_pc <= 0x4E3B { crate::recomp::b_1c_1::f_1c_4d0d(g); return; }
        if v_pc >= 0x4E3F && v_pc <= 0x4F50 { crate::recomp::b_1c_1::f_1c_4e3f(g); return; }
        if v_pc >= 0x4F54 && v_pc <= 0x5094 { crate::recomp::b_1c_1::f_1c_4f54(g); return; }
        if v_pc >= 0x509C && v_pc <= 0x5176 { crate::recomp::b_1c_1::f_1c_509c(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x517B && v_pc <= 0x618B {
        if v_pc >= 0x517B && v_pc <= 0x52FF { crate::recomp::b_1c_2::f_1c_517b(g); return; }
        if v_pc >= 0x5302 && v_pc <= 0x5797 { crate::recomp::b_1c_2::f_1c_5302(g); return; }
        if v_pc >= 0x57AB && v_pc <= 0x598A { crate::recomp::b_1c_2::f_1c_57ab(g); return; }
        if v_pc >= 0x5996 && v_pc <= 0x5D21 { crate::recomp::b_1c_2::f_1c_5996(g); return; }
        if v_pc >= 0x5D24 && v_pc <= 0x5E0C { crate::recomp::b_1c_2::f_1c_5d24(g); return; }
        if v_pc >= 0x5E0D && v_pc <= 0x5FCB { crate::recomp::b_1c_2::f_1c_5e0d(g); return; }
        if v_pc >= 0x5FCF && v_pc <= 0x60BD { crate::recomp::b_1c_2::f_1c_5fcf(g); return; }
        if v_pc >= 0x60C6 && v_pc <= 0x618B { crate::recomp::b_1c_2::f_1c_60c6(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x619D && v_pc <= 0x7994 {
        if v_pc >= 0x619D && v_pc <= 0x627E { crate::recomp::b_1c_3::f_1c_619d(g); return; }
        if v_pc >= 0x6289 && v_pc <= 0x633D { crate::recomp::b_1c_3::f_1c_6289(g); return; }
        if v_pc >= 0x633E && v_pc <= 0x6419 { crate::recomp::b_1c_3::f_1c_633e(g); return; }
        if v_pc >= 0x641C && v_pc <= 0x6501 { crate::recomp::b_1c_3::f_1c_641c(g); return; }
        if v_pc >= 0x6503 && v_pc <= 0x65D8 { crate::recomp::b_1c_3::f_1c_6503(g); return; }
        if v_pc >= 0x65D9 && v_pc <= 0x6F82 { crate::recomp::b_1c_3::f_1c_65d9(g); return; }
        if v_pc >= 0x6FAF && v_pc <= 0x72E8 { crate::recomp::b_1c_3::f_1c_6faf(g); return; }
        if v_pc >= 0x7311 && v_pc <= 0x7994 { crate::recomp::b_1c_3::f_1c_7311(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x7997 && v_pc <= 0x7EAA {
        if v_pc >= 0x7997 && v_pc <= 0x7A9E { crate::recomp::b_1c_4::f_1c_7997(g); return; }
        if v_pc >= 0x7AA3 && v_pc <= 0x7DFA { crate::recomp::b_1c_4::f_1c_7aa3(g); return; }
        if v_pc >= 0x7E05 && v_pc <= 0x7EAA { crate::recomp::b_1c_4::f_1c_7e05(g); return; }
        g.on_uncompiled();
        return;
    }
    g.on_uncompiled();
}
