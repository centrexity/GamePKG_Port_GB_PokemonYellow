// Static PC dispatcher for Pokemon Yellow ROM bank 0x0F.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x4017 && v_pc <= 0x46C3 {
        if v_pc >= 0x4017 && v_pc <= 0x40CA { crate::recomp::b_0f_0::f_0f_4017(g); return; }
        if v_pc >= 0x40D1 && v_pc <= 0x4198 { crate::recomp::b_0f_0::f_0f_40d1(g); return; }
        if v_pc >= 0x41A0 && v_pc <= 0x427D { crate::recomp::b_0f_0::f_0f_41a0(g); return; }
        if v_pc >= 0x4282 && v_pc <= 0x4348 { crate::recomp::b_0f_0::f_0f_4282(g); return; }
        if v_pc >= 0x434A && v_pc <= 0x43D3 { crate::recomp::b_0f_0::f_0f_434a(g); return; }
        if v_pc >= 0x43DE && v_pc <= 0x44FB { crate::recomp::b_0f_0::f_0f_43de(g); return; }
        if v_pc >= 0x4504 && v_pc <= 0x45E9 { crate::recomp::b_0f_0::f_0f_4504(g); return; }
        if v_pc >= 0x45EC && v_pc <= 0x46C3 { crate::recomp::b_0f_0::f_0f_45ec(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x46C5 && v_pc <= 0x4EDF {
        if v_pc >= 0x46C5 && v_pc <= 0x479E { crate::recomp::b_0f_1::f_0f_46c5(g); return; }
        if v_pc >= 0x47A8 && v_pc <= 0x488A { crate::recomp::b_0f_1::f_0f_47a8(g); return; }
        if v_pc >= 0x488D && v_pc <= 0x496D { crate::recomp::b_0f_1::f_0f_488d(g); return; }
        if v_pc >= 0x4972 && v_pc <= 0x4A97 { crate::recomp::b_0f_1::f_0f_4972(g); return; }
        if v_pc >= 0x4A9C && v_pc <= 0x4BA3 { crate::recomp::b_0f_1::f_0f_4a9c(g); return; }
        if v_pc >= 0x4BA6 && v_pc <= 0x4CA8 { crate::recomp::b_0f_1::f_0f_4ba6(g); return; }
        if v_pc >= 0x4CB1 && v_pc <= 0x4DCF { crate::recomp::b_0f_1::f_0f_4cb1(g); return; }
        if v_pc >= 0x4DD2 && v_pc <= 0x4EDF { crate::recomp::b_0f_1::f_0f_4dd2(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x4EE8 && v_pc <= 0x5753 {
        if v_pc >= 0x4EE8 && v_pc <= 0x4FF8 { crate::recomp::b_0f_2::f_0f_4ee8(g); return; }
        if v_pc >= 0x5005 && v_pc <= 0x50F6 { crate::recomp::b_0f_2::f_0f_5005(g); return; }
        if v_pc >= 0x50F9 && v_pc <= 0x51DB { crate::recomp::b_0f_2::f_0f_50f9(g); return; }
        if v_pc >= 0x51E3 && v_pc <= 0x52AA { crate::recomp::b_0f_2::f_0f_51e3(g); return; }
        if v_pc >= 0x52B2 && v_pc <= 0x538A { crate::recomp::b_0f_2::f_0f_52b2(g); return; }
        if v_pc >= 0x5390 && v_pc <= 0x547B { crate::recomp::b_0f_2::f_0f_5390(g); return; }
        if v_pc >= 0x5486 && v_pc <= 0x55FF { crate::recomp::b_0f_2::f_0f_5486(g); return; }
        if v_pc >= 0x5606 && v_pc <= 0x5753 { crate::recomp::b_0f_2::f_0f_5606(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x5759 && v_pc <= 0x5EFB {
        if v_pc >= 0x5759 && v_pc <= 0x5806 { crate::recomp::b_0f_3::f_0f_5759(g); return; }
        if v_pc >= 0x5809 && v_pc <= 0x58C2 { crate::recomp::b_0f_3::f_0f_5809(g); return; }
        if v_pc >= 0x58C8 && v_pc <= 0x5986 { crate::recomp::b_0f_3::f_0f_58c8(g); return; }
        if v_pc >= 0x5987 && v_pc <= 0x5A50 { crate::recomp::b_0f_3::f_0f_5987(g); return; }
        if v_pc >= 0x5A56 && v_pc <= 0x5B66 { crate::recomp::b_0f_3::f_0f_5a56(g); return; }
        if v_pc >= 0x5B71 && v_pc <= 0x5C9B { crate::recomp::b_0f_3::f_0f_5b71(g); return; }
        if v_pc >= 0x5CA4 && v_pc <= 0x5E23 { crate::recomp::b_0f_3::f_0f_5ca4(g); return; }
        if v_pc >= 0x5E2C && v_pc <= 0x5EFB { crate::recomp::b_0f_3::f_0f_5e2c(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x5F00 && v_pc <= 0x67F7 {
        if v_pc >= 0x5F00 && v_pc <= 0x603F { crate::recomp::b_0f_4::f_0f_5f00(g); return; }
        if v_pc >= 0x6048 && v_pc <= 0x6150 { crate::recomp::b_0f_4::f_0f_6048(g); return; }
        if v_pc >= 0x6154 && v_pc <= 0x621F { crate::recomp::b_0f_4::f_0f_6154(g); return; }
        if v_pc >= 0x6228 && v_pc <= 0x6321 { crate::recomp::b_0f_4::f_0f_6228(g); return; }
        if v_pc >= 0x6328 && v_pc <= 0x6458 { crate::recomp::b_0f_4::f_0f_6328(g); return; }
        if v_pc >= 0x645A && v_pc <= 0x6540 { crate::recomp::b_0f_4::f_0f_645a(g); return; }
        if v_pc >= 0x6546 && v_pc <= 0x6717 { crate::recomp::b_0f_4::f_0f_6546(g); return; }
        if v_pc >= 0x671A && v_pc <= 0x67F7 { crate::recomp::b_0f_4::f_0f_671a(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x67FD && v_pc <= 0x7020 {
        if v_pc >= 0x67FD && v_pc <= 0x68D3 { crate::recomp::b_0f_5::f_0f_67fd(g); return; }
        if v_pc >= 0x68D6 && v_pc <= 0x697C { crate::recomp::b_0f_5::f_0f_68d6(g); return; }
        if v_pc >= 0x697F && v_pc <= 0x6A45 { crate::recomp::b_0f_5::f_0f_697f(g); return; }
        if v_pc >= 0x6A49 && v_pc <= 0x6B53 { crate::recomp::b_0f_5::f_0f_6a49(g); return; }
        if v_pc >= 0x6B59 && v_pc <= 0x6C81 { crate::recomp::b_0f_5::f_0f_6b59(g); return; }
        if v_pc >= 0x6C87 && v_pc <= 0x6DEF { crate::recomp::b_0f_5::f_0f_6c87(g); return; }
        if v_pc >= 0x6DF2 && v_pc <= 0x6F09 { crate::recomp::b_0f_5::f_0f_6df2(g); return; }
        if v_pc >= 0x6F0B && v_pc <= 0x7020 { crate::recomp::b_0f_5::f_0f_6f0b(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x7027 && v_pc <= 0x7837 {
        if v_pc >= 0x7027 && v_pc <= 0x71B9 { crate::recomp::b_0f_6::f_0f_7027(g); return; }
        if v_pc >= 0x71BA && v_pc <= 0x7296 { crate::recomp::b_0f_6::f_0f_71ba(g); return; }
        if v_pc >= 0x7297 && v_pc <= 0x7363 { crate::recomp::b_0f_6::f_0f_7297(g); return; }
        if v_pc >= 0x7368 && v_pc <= 0x7480 { crate::recomp::b_0f_6::f_0f_7368(g); return; }
        if v_pc >= 0x7485 && v_pc <= 0x755F { crate::recomp::b_0f_6::f_0f_7485(g); return; }
        if v_pc >= 0x7568 && v_pc <= 0x7643 { crate::recomp::b_0f_6::f_0f_7568(g); return; }
        if v_pc >= 0x7646 && v_pc <= 0x7774 { crate::recomp::b_0f_6::f_0f_7646(g); return; }
        if v_pc >= 0x7777 && v_pc <= 0x7837 { crate::recomp::b_0f_6::f_0f_7777(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x783A && v_pc <= 0x7CA1 {
        if v_pc >= 0x783A && v_pc <= 0x791C { crate::recomp::b_0f_7::f_0f_783a(g); return; }
        if v_pc >= 0x7924 && v_pc <= 0x79E8 { crate::recomp::b_0f_7::f_0f_7924(g); return; }
        if v_pc >= 0x79EE && v_pc <= 0x7AE1 { crate::recomp::b_0f_7::f_0f_79ee(g); return; }
        if v_pc >= 0x7AE9 && v_pc <= 0x7CA1 { crate::recomp::b_0f_7::f_0f_7ae9(g); return; }
        g.on_uncompiled();
        return;
    }
    g.on_uncompiled();
}
