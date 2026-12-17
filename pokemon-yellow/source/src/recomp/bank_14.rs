// Static PC dispatcher for Pokemon Yellow ROM bank 0x14.

use crate::gb::Gb;

pub fn dispatch(g: &mut Gb) {
    let v_pc = g.pc;
    if v_pc >= 0x493B && v_pc <= 0x5BF6 {
        if v_pc >= 0x493B && v_pc <= 0x4DFA { crate::recomp::b_14_0::f_14_493b(g); return; }
        if v_pc >= 0x4E00 && v_pc <= 0x4FA5 { crate::recomp::b_14_0::f_14_4e00(g); return; }
        if v_pc >= 0x4FB5 && v_pc <= 0x50B5 { crate::recomp::b_14_0::f_14_4fb5(g); return; }
        if v_pc >= 0x50C5 && v_pc <= 0x51DD { crate::recomp::b_14_0::f_14_50c5(g); return; }
        if v_pc >= 0x51E1 && v_pc <= 0x532D { crate::recomp::b_14_0::f_14_51e1(g); return; }
        if v_pc >= 0x533B && v_pc <= 0x55F6 { crate::recomp::b_14_0::f_14_533b(g); return; }
        if v_pc >= 0x5602 && v_pc <= 0x57FF { crate::recomp::b_14_0::f_14_5602(g); return; }
        if v_pc >= 0x5804 && v_pc <= 0x5BF6 { crate::recomp::b_14_0::f_14_5804(g); return; }
        g.on_uncompiled();
        return;
    }
    if v_pc >= 0x5C0A && v_pc <= 0x778E {
        if v_pc >= 0x5C0A && v_pc <= 0x5E49 { crate::recomp::b_14_1::f_14_5c0a(g); return; }
        if v_pc >= 0x5E57 && v_pc <= 0x621A { crate::recomp::b_14_1::f_14_5e57(g); return; }
        if v_pc >= 0x621D && v_pc <= 0x6491 { crate::recomp::b_14_1::f_14_621d(g); return; }
        if v_pc >= 0x6495 && v_pc <= 0x66C8 { crate::recomp::b_14_1::f_14_6495(g); return; }
        if v_pc >= 0x66CB && v_pc <= 0x6846 { crate::recomp::b_14_1::f_14_66cb(g); return; }
        if v_pc >= 0x684C && v_pc <= 0x778E { crate::recomp::b_14_1::f_14_684c(g); return; }
        g.on_uncompiled();
        return;
    }
    g.on_uncompiled();
}
