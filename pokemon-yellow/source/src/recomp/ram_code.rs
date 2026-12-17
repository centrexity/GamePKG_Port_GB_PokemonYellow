// Statically compiled RAM routines for Pokemon Yellow.
// The only RAM code executed by Pokemon Yellow is `hDMARoutine` at $FF80 (OAM DMA).

use crate::gb::Gb;

pub fn dispatch_ram(g: &mut Gb) {
    if g.pc == 0xFF80 {
        // Exact hDMARoutine:
        //   ld a, HIGH(wShadowOAM) ($C3)
        //   ldh [rDMA], a          ($FF46)
        //   ld a, 40
        // .wait: dec a; jr nz, .wait
        //   ret
        g.tick(8);
        g.a = 0xC3;
        g.tick(8);
        g.write8(0xFF46, g.a);
        g.tick(8);
        // 40 iterations of (dec a [4] + jr nz [12]) - 4 on last = 636 T-cycles
        g.tick(636);
        g.a = 0;
        g.f = (g.f & 0x10) | 0xC0;
        g.tick(8);
        g.pc = g.pop16();
        return;
    }
    g.on_uncompiled();
}
