// Static PC dispatcher for Pokemon Yellow ROM bank 0x00.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc <= 0x06EC {
        if v_pc <= 0x00AC { crate::recomp::b_00_0::f_00_0000(g); return; }
        if v_pc >= 0x00B0 && v_pc <= 0x0198 { crate::recomp::b_00_0::f_00_00b0(g); return; }
        if v_pc >= 0x0199 && v_pc <= 0x0245 { crate::recomp::b_00_0::f_00_0199(g); return; }
        if v_pc >= 0x0248 && v_pc <= 0x02F5 { crate::recomp::b_00_0::f_00_0248(g); return; }
        if v_pc >= 0x02F8 && v_pc <= 0x03D5 { crate::recomp::b_00_0::f_00_02f8(g); return; }
        if v_pc >= 0x03D8 && v_pc <= 0x04A8 { crate::recomp::b_00_0::f_00_03d8(g); return; }
        if v_pc >= 0x04AD && v_pc <= 0x0584 { crate::recomp::b_00_0::f_00_04ad(g); return; }
        if v_pc >= 0x0586 && v_pc <= 0x06EC { crate::recomp::b_00_0::f_00_0586(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x06EF && v_pc <= 0x0DBD {
        if v_pc >= 0x06EF && v_pc <= 0x0791 { crate::recomp::b_00_1::f_00_06ef(g); return; }
        if v_pc >= 0x0794 && v_pc <= 0x086D { crate::recomp::b_00_1::f_00_0794(g); return; }
        if v_pc >= 0x0873 && v_pc <= 0x096C { crate::recomp::b_00_1::f_00_0873(g); return; }
        if v_pc >= 0x096F && v_pc <= 0x0A17 { crate::recomp::b_00_1::f_00_096f(g); return; }
        if v_pc >= 0x0A1A && v_pc <= 0x0AC7 { crate::recomp::b_00_1::f_00_0a1a(g); return; }
        if v_pc >= 0x0AC9 && v_pc <= 0x0BB6 { crate::recomp::b_00_1::f_00_0ac9(g); return; }
        if v_pc >= 0x0BBC && v_pc <= 0x0CDC { crate::recomp::b_00_1::f_00_0bbc(g); return; }
        if v_pc >= 0x0CE2 && v_pc <= 0x0DBD { crate::recomp::b_00_1::f_00_0ce2(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x0DC9 && v_pc <= 0x1574 {
        if v_pc >= 0x0DC9 && v_pc <= 0x0EBC { crate::recomp::b_00_2::f_00_0dc9(g); return; }
        if v_pc >= 0x0ECA && v_pc <= 0x0F9F { crate::recomp::b_00_2::f_00_0eca(g); return; }
        if v_pc >= 0x0FA4 && v_pc <= 0x10C8 { crate::recomp::b_00_2::f_00_0fa4(g); return; }
        if v_pc >= 0x10CE && v_pc <= 0x11C1 { crate::recomp::b_00_2::f_00_10ce(g); return; }
        if v_pc >= 0x11C8 && v_pc <= 0x12A0 { crate::recomp::b_00_2::f_00_11c8(g); return; }
        if v_pc >= 0x12A2 && v_pc <= 0x139A { crate::recomp::b_00_2::f_00_12a2(g); return; }
        if v_pc >= 0x139F && v_pc <= 0x147A { crate::recomp::b_00_2::f_00_139f(g); return; }
        if v_pc >= 0x1480 && v_pc <= 0x1574 { crate::recomp::b_00_2::f_00_1480(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x1578 && v_pc <= 0x1DB3 {
        if v_pc >= 0x1578 && v_pc <= 0x1654 { crate::recomp::b_00_3::f_00_1578(g); return; }
        if v_pc >= 0x1659 && v_pc <= 0x1712 { crate::recomp::b_00_3::f_00_1659(g); return; }
        if v_pc >= 0x171A && v_pc <= 0x17B6 { crate::recomp::b_00_3::f_00_171a(g); return; }
        if v_pc >= 0x17BA && v_pc <= 0x18AE { crate::recomp::b_00_3::f_00_17ba(g); return; }
        if v_pc >= 0x18B7 && v_pc <= 0x1990 { crate::recomp::b_00_3::f_00_18b7(g); return; }
        if v_pc >= 0x199E && v_pc <= 0x1AB6 { crate::recomp::b_00_3::f_00_199e(g); return; }
        if v_pc >= 0x1AC9 && v_pc <= 0x1C12 { crate::recomp::b_00_3::f_00_1ac9(g); return; }
        if v_pc >= 0x1C21 && v_pc <= 0x1DB3 { crate::recomp::b_00_3::f_00_1c21(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x1DB6 && v_pc <= 0x24A0 {
        if v_pc >= 0x1DB6 && v_pc <= 0x1E7B { crate::recomp::b_00_4::f_00_1db6(g); return; }
        if v_pc >= 0x1E7C && v_pc <= 0x1F64 { crate::recomp::b_00_4::f_00_1e7c(g); return; }
        if v_pc >= 0x1F73 && v_pc <= 0x2042 { crate::recomp::b_00_4::f_00_1f73(g); return; }
        if v_pc >= 0x2048 && v_pc <= 0x20F2 { crate::recomp::b_00_4::f_00_2048(g); return; }
        if v_pc >= 0x20F6 && v_pc <= 0x219D { crate::recomp::b_00_4::f_00_20f6(g); return; }
        if v_pc >= 0x21A4 && v_pc <= 0x2273 { crate::recomp::b_00_4::f_00_21a4(g); return; }
        if v_pc >= 0x2284 && v_pc <= 0x23D1 { crate::recomp::b_00_4::f_00_2284(g); return; }
        if v_pc >= 0x23D2 && v_pc <= 0x24A0 { crate::recomp::b_00_4::f_00_23d2(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x24A8 && v_pc <= 0x2C44 {
        if v_pc >= 0x24A8 && v_pc <= 0x25BD { crate::recomp::b_00_5::f_00_24a8(g); return; }
        if v_pc >= 0x25C1 && v_pc <= 0x26EB { crate::recomp::b_00_5::f_00_25c1(g); return; }
        if v_pc >= 0x26F5 && v_pc <= 0x27E9 { crate::recomp::b_00_5::f_00_26f5(g); return; }
        if v_pc >= 0x27FA && v_pc <= 0x28D8 { crate::recomp::b_00_5::f_00_27fa(g); return; }
        if v_pc >= 0x28DE && v_pc <= 0x29C6 { crate::recomp::b_00_5::f_00_28de(g); return; }
        if v_pc >= 0x29CE && v_pc <= 0x2A7B { crate::recomp::b_00_5::f_00_29ce(g); return; }
        if v_pc >= 0x2A7E && v_pc <= 0x2B53 { crate::recomp::b_00_5::f_00_2a7e(g); return; }
        if v_pc >= 0x2B5A && v_pc <= 0x2C44 { crate::recomp::b_00_5::f_00_2b5a(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x2C48 && v_pc <= 0x34C4 {
        if v_pc >= 0x2C48 && v_pc <= 0x2D1C { crate::recomp::b_00_6::f_00_2c48(g); return; }
        if v_pc >= 0x2D21 && v_pc <= 0x2E40 { crate::recomp::b_00_6::f_00_2d21(g); return; }
        if v_pc >= 0x2E5B && v_pc <= 0x2F7B { crate::recomp::b_00_6::f_00_2e5b(g); return; }
        if v_pc >= 0x2F7E && v_pc <= 0x3040 { crate::recomp::b_00_6::f_00_2f7e(g); return; }
        if v_pc >= 0x3046 && v_pc <= 0x312F { crate::recomp::b_00_6::f_00_3046(g); return; }
        if v_pc >= 0x313F && v_pc <= 0x3273 { crate::recomp::b_00_6::f_00_313f(g); return; }
        if v_pc >= 0x3283 && v_pc <= 0x33BB { crate::recomp::b_00_6::f_00_3283(g); return; }
        if v_pc >= 0x33BD && v_pc <= 0x34C4 { crate::recomp::b_00_6::f_00_33bd(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x34C8 && v_pc <= 0x3C29 {
        if v_pc >= 0x34C8 && v_pc <= 0x35BB { crate::recomp::b_00_7::f_00_34c8(g); return; }
        if v_pc >= 0x35C3 && v_pc <= 0x36E3 { crate::recomp::b_00_7::f_00_35c3(g); return; }
        if v_pc >= 0x36EC && v_pc <= 0x37EC { crate::recomp::b_00_7::f_00_36ec(g); return; }
        if v_pc >= 0x37F0 && v_pc <= 0x38A5 { crate::recomp::b_00_7::f_00_37f0(g); return; }
        if v_pc >= 0x38AA && v_pc <= 0x3974 { crate::recomp::b_00_7::f_00_38aa(g); return; }
        if v_pc >= 0x3982 && v_pc <= 0x3A6F { crate::recomp::b_00_7::f_00_3982(g); return; }
        if v_pc >= 0x3A73 && v_pc <= 0x3B39 { crate::recomp::b_00_7::f_00_3a73(g); return; }
        if v_pc >= 0x3B3D && v_pc <= 0x3C29 { crate::recomp::b_00_7::f_00_3b3d(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x3C2C && v_pc <= 0x3F78 {
        if v_pc >= 0x3C2C && v_pc <= 0x3D16 { crate::recomp::b_00_8::f_00_3c2c(g); return; }
        if v_pc >= 0x3D19 && v_pc <= 0x3DC5 { crate::recomp::b_00_8::f_00_3d19(g); return; }
        if v_pc >= 0x3DCC && v_pc <= 0x3E59 { crate::recomp::b_00_8::f_00_3dcc(g); return; }
        if v_pc >= 0x3E6D && v_pc <= 0x3F78 { crate::recomp::b_00_8::f_00_3e6d(g); return; }
        g.on_uncompiled();
        return;
    }
    g.on_uncompiled();
}
