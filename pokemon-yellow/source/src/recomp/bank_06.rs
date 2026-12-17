// Static PC dispatcher for Pokemon Yellow ROM bank 0x06.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x4DFA && v_pc <= 0x5884 {
        if v_pc >= 0x4DFA && v_pc <= 0x4F9E { crate::recomp::b_06_0::f_06_4dfa(g); return; }
        if v_pc >= 0x4FA4 && v_pc <= 0x50BE { crate::recomp::b_06_0::f_06_4fa4(g); return; }
        if v_pc >= 0x50C4 && v_pc <= 0x51EB { crate::recomp::b_06_0::f_06_50c4(g); return; }
        if v_pc >= 0x51F9 && v_pc <= 0x5328 { crate::recomp::b_06_0::f_06_51f9(g); return; }
        if v_pc >= 0x532E && v_pc <= 0x548C { crate::recomp::b_06_0::f_06_532e(g); return; }
        if v_pc >= 0x54A6 && v_pc <= 0x55F7 { crate::recomp::b_06_0::f_06_54a6(g); return; }
        if v_pc >= 0x5601 && v_pc <= 0x5759 { crate::recomp::b_06_0::f_06_5601(g); return; }
        if v_pc >= 0x575B && v_pc <= 0x5884 { crate::recomp::b_06_0::f_06_575b(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x588A && v_pc <= 0x688A {
        if v_pc >= 0x588A && v_pc <= 0x599B { crate::recomp::b_06_1::f_06_588a(g); return; }
        if v_pc >= 0x599F && v_pc <= 0x5C3E { crate::recomp::b_06_1::f_06_599f(g); return; }
        if v_pc >= 0x5C45 && v_pc <= 0x5E67 { crate::recomp::b_06_1::f_06_5c45(g); return; }
        if v_pc >= 0x5E73 && v_pc <= 0x60B3 { crate::recomp::b_06_1::f_06_5e73(g); return; }
        if v_pc >= 0x60B6 && v_pc <= 0x6396 { crate::recomp::b_06_1::f_06_60b6(g); return; }
        if v_pc >= 0x63A4 && v_pc <= 0x6642 { crate::recomp::b_06_1::f_06_63a4(g); return; }
        if v_pc >= 0x664D && v_pc <= 0x6828 { crate::recomp::b_06_1::f_06_664d(g); return; }
        if v_pc >= 0x682B && v_pc <= 0x688A { crate::recomp::b_06_1::f_06_682b(g); return; }
        g.on_uncompiled();
        return;
    }
    g.on_uncompiled();
}
