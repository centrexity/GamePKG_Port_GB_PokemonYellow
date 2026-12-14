// 60 Hz-ish fixed step matching gen1recomp's GB_HZ = 4194304 / 70224.
// Values are integer microseconds so the port stays deterministic.

pub const STEP_US: u64 = 16743;

pub fn advance(accumulator: &mut u64, delta_us: u64, limit: u64) -> u32 {
    let mut delta = delta_us;
    if delta > limit {
        delta = limit;
    }
    *accumulator += delta;
    let mut steps = 0u32;
    while *accumulator >= STEP_US && steps < 8 {
        *accumulator -= STEP_US;
        steps += 1;
    }
    if steps == 8 {
        *accumulator = 0;
    }
    steps
}
