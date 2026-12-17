// Static PC dispatcher for Pokemon Yellow ROM bank 0x3C.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x4000 && v_pc <= 0x5B1B {
        if v_pc >= 0x4000 && v_pc <= 0x41F5 { crate::recomp::b_3c_0::f_3c_4000(g); return; }
        if v_pc >= 0x41F8 && v_pc <= 0x44FA { crate::recomp::b_3c_0::f_3c_41f8(g); return; }
        if v_pc >= 0x452C && v_pc <= 0x4F26 { crate::recomp::b_3c_0::f_3c_452c(g); return; }
        if v_pc >= 0x4F2E && v_pc <= 0x5008 { crate::recomp::b_3c_0::f_3c_4f2e(g); return; }
        if v_pc >= 0x500B && v_pc <= 0x50E1 { crate::recomp::b_3c_0::f_3c_500b(g); return; }
        if v_pc >= 0x50E4 && v_pc <= 0x58FE { crate::recomp::b_3c_0::f_3c_50e4(g); return; }
        if v_pc >= 0x5901 && v_pc <= 0x5A01 { crate::recomp::b_3c_0::f_3c_5901(g); return; }
        if v_pc >= 0x5A09 && v_pc <= 0x5B1B { crate::recomp::b_3c_0::f_3c_5a09(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x5B21 && v_pc <= 0x667C {
        if v_pc >= 0x5B21 && v_pc <= 0x5C03 { crate::recomp::b_3c_1::f_3c_5b21(g); return; }
        if v_pc >= 0x5C09 && v_pc <= 0x5CE7 { crate::recomp::b_3c_1::f_3c_5c09(g); return; }
        if v_pc >= 0x5CEE && v_pc <= 0x5E06 { crate::recomp::b_3c_1::f_3c_5cee(g); return; }
        if v_pc >= 0x5E0C && v_pc <= 0x5F23 { crate::recomp::b_3c_1::f_3c_5e0c(g); return; }
        if v_pc >= 0x5F2B && v_pc <= 0x601F { crate::recomp::b_3c_1::f_3c_5f2b(g); return; }
        if v_pc >= 0x6024 && v_pc <= 0x6199 { crate::recomp::b_3c_1::f_3c_6024(g); return; }
        if v_pc >= 0x61A1 && v_pc <= 0x64B5 { crate::recomp::b_3c_1::f_3c_61a1(g); return; }
        if v_pc >= 0x64B8 && v_pc <= 0x667C { crate::recomp::b_3c_1::f_3c_64b8(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x667F && v_pc <= 0x6D25 {
        if v_pc >= 0x667F && v_pc <= 0x684A { crate::recomp::b_3c_2::f_3c_667f(g); return; }
        if v_pc >= 0x6851 && v_pc <= 0x6943 { crate::recomp::b_3c_2::f_3c_6851(g); return; }
        if v_pc >= 0x6956 && v_pc <= 0x6AE8 { crate::recomp::b_3c_2::f_3c_6956(g); return; }
        if v_pc >= 0x6AFA && v_pc <= 0x6BD5 { crate::recomp::b_3c_2::f_3c_6afa(g); return; }
        if v_pc >= 0x6C0B && v_pc <= 0x6D25 { crate::recomp::b_3c_2::f_3c_6c0b(g); return; }
        g.on_uncompiled();
        return;
    }
    g.on_uncompiled();
}
