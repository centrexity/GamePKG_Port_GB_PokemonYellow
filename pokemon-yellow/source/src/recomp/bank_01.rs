// Static PC dispatcher for Pokemon Yellow ROM bank 0x01.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x4000 && v_pc <= 0x4DFE {
        if v_pc >= 0x4000 && v_pc <= 0x418E { crate::recomp::b_01_0::f_01_4000(g); return; }
        if v_pc >= 0x419C && v_pc <= 0x4275 { crate::recomp::b_01_0::f_01_419c(g); return; }
        if v_pc >= 0x427B && v_pc <= 0x4390 { crate::recomp::b_01_0::f_01_427b(g); return; }
        if v_pc >= 0x4393 && v_pc <= 0x4611 { crate::recomp::b_01_0::f_01_4393(g); return; }
        if v_pc >= 0x4726 && v_pc <= 0x4A5F { crate::recomp::b_01_0::f_01_4726(g); return; }
        if v_pc >= 0x4A7B && v_pc <= 0x4C3A { crate::recomp::b_01_0::f_01_4a7b(g); return; }
        if v_pc >= 0x4C41 && v_pc <= 0x4D17 { crate::recomp::b_01_0::f_01_4c41(g); return; }
        if v_pc >= 0x4D19 && v_pc <= 0x4DFE { crate::recomp::b_01_0::f_01_4d19(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x4E08 && v_pc <= 0x5547 {
        if v_pc >= 0x4E08 && v_pc <= 0x4ED9 { crate::recomp::b_01_1::f_01_4e08(g); return; }
        if v_pc >= 0x4EDA && v_pc <= 0x4FE1 { crate::recomp::b_01_1::f_01_4eda(g); return; }
        if v_pc >= 0x4FE5 && v_pc <= 0x50A7 { crate::recomp::b_01_1::f_01_4fe5(g); return; }
        if v_pc >= 0x50B2 && v_pc <= 0x51C2 { crate::recomp::b_01_1::f_01_50b2(g); return; }
        if v_pc >= 0x51C6 && v_pc <= 0x52A8 { crate::recomp::b_01_1::f_01_51c6(g); return; }
        if v_pc >= 0x52AA && v_pc <= 0x53A5 { crate::recomp::b_01_1::f_01_52aa(g); return; }
        if v_pc >= 0x53AA && v_pc <= 0x5462 { crate::recomp::b_01_1::f_01_53aa(g); return; }
        if v_pc >= 0x5465 && v_pc <= 0x5547 { crate::recomp::b_01_1::f_01_5465(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x5558 && v_pc <= 0x5ECB {
        if v_pc >= 0x5558 && v_pc <= 0x56AB { crate::recomp::b_01_2::f_01_5558(g); return; }
        if v_pc >= 0x56B3 && v_pc <= 0x57B8 { crate::recomp::b_01_2::f_01_56b3(g); return; }
        if v_pc >= 0x57D0 && v_pc <= 0x58CD { crate::recomp::b_01_2::f_01_57d0(g); return; }
        if v_pc >= 0x58CF && v_pc <= 0x5A3E { crate::recomp::b_01_2::f_01_58cf(g); return; }
        if v_pc >= 0x5A6A && v_pc <= 0x5B89 { crate::recomp::b_01_2::f_01_5a6a(g); return; }
        if v_pc >= 0x5B91 && v_pc <= 0x5C64 { crate::recomp::b_01_2::f_01_5b91(g); return; }
        if v_pc >= 0x5C67 && v_pc <= 0x5D73 { crate::recomp::b_01_2::f_01_5c67(g); return; }
        if v_pc >= 0x5D7C && v_pc <= 0x5ECB { crate::recomp::b_01_2::f_01_5d7c(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x5ECE && v_pc <= 0x67AB {
        if v_pc >= 0x5ECE && v_pc <= 0x5F97 { crate::recomp::b_01_3::f_01_5ece(g); return; }
        if v_pc >= 0x5F9C && v_pc <= 0x6069 { crate::recomp::b_01_3::f_01_5f9c(g); return; }
        if v_pc >= 0x606F && v_pc <= 0x6172 { crate::recomp::b_01_3::f_01_606f(g); return; }
        if v_pc >= 0x6178 && v_pc <= 0x6307 { crate::recomp::b_01_3::f_01_6178(g); return; }
        if v_pc >= 0x6310 && v_pc <= 0x6417 { crate::recomp::b_01_3::f_01_6310(g); return; }
        if v_pc >= 0x641E && v_pc <= 0x64ED { crate::recomp::b_01_3::f_01_641e(g); return; }
        if v_pc >= 0x64F9 && v_pc <= 0x66A4 { crate::recomp::b_01_3::f_01_64f9(g); return; }
        if v_pc >= 0x66B2 && v_pc <= 0x67AB { crate::recomp::b_01_3::f_01_66b2(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x67AD && v_pc <= 0x708F {
        if v_pc >= 0x67AD && v_pc <= 0x6920 { crate::recomp::b_01_4::f_01_67ad(g); return; }
        if v_pc >= 0x6940 && v_pc <= 0x6A5D { crate::recomp::b_01_4::f_01_6940(g); return; }
        if v_pc >= 0x6A6B && v_pc <= 0x6B41 { crate::recomp::b_01_4::f_01_6a6b(g); return; }
        if v_pc >= 0x6B44 && v_pc <= 0x6C65 { crate::recomp::b_01_4::f_01_6b44(g); return; }
        if v_pc >= 0x6C73 && v_pc <= 0x6DB3 { crate::recomp::b_01_4::f_01_6c73(g); return; }
        if v_pc >= 0x6DBE && v_pc <= 0x6E74 { crate::recomp::b_01_4::f_01_6dbe(g); return; }
        if v_pc >= 0x6E77 && v_pc <= 0x6F64 { crate::recomp::b_01_4::f_01_6e77(g); return; }
        if v_pc >= 0x6F69 && v_pc <= 0x708F { crate::recomp::b_01_4::f_01_6f69(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x7092 && v_pc <= 0x7FC9 {
        if v_pc >= 0x7092 && v_pc <= 0x7178 { crate::recomp::b_01_5::f_01_7092(g); return; }
        if v_pc >= 0x71AC && v_pc <= 0x7263 { crate::recomp::b_01_5::f_01_71ac(g); return; }
        if v_pc >= 0x7266 && v_pc <= 0x74CE { crate::recomp::b_01_5::f_01_7266(g); return; }
        if v_pc >= 0x74D0 && v_pc <= 0x768A { crate::recomp::b_01_5::f_01_74d0(g); return; }
        if v_pc >= 0x7691 && v_pc <= 0x79E7 { crate::recomp::b_01_5::f_01_7691(g); return; }
        if v_pc >= 0x79EC && v_pc <= 0x7AB9 { crate::recomp::b_01_5::f_01_79ec(g); return; }
        if v_pc >= 0x7ABC && v_pc <= 0x7FC9 { crate::recomp::b_01_5::f_01_7abc(g); return; }
        g.on_uncompiled();
        return;
    }
    g.on_uncompiled();
}
