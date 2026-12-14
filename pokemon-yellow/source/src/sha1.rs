// Streaming SHA-1 with no heap growth: the ROM is hashed in bounded 64-byte
// blocks through GamePKG's native services. The message schedule uses the
// compatibility layer's fixed-width SIMD helpers, so the same guest source
// compiles to SSE2, NEON, AVX2 or the reviewed scalar fallback.

use crate::gamepkg;

fn compress(state: &mut [u32; 5], block: &[u8; 64]) {
    let mut words = [0u32; 80];
    let mut i = 0usize;
    while i < 16 {
        let at = i * 4;
        words[i] = ((block[at] as u32) << 24)
            | ((block[at + 1] as u32) << 16)
            | ((block[at + 2] as u32) << 8)
            | (block[at + 3] as u32);
        i += 1;
    }
    while i + 2 < 80 {
        let near = [words[i - 3], words[i - 2], words[i - 1], 0u32];
        let middle = [words[i - 8], words[i - 7], words[i - 6], 0u32];
        let distant = [words[i - 14], words[i - 13], words[i - 12], 0u32];
        let oldest = [words[i - 16], words[i - 15], words[i - 14], 0u32];
        let mixed = gamepkg::simd_u32x4_xor(
            gamepkg::simd_u32x4_xor(near, middle),
            gamepkg::simd_u32x4_xor(distant, oldest),
        );
        let shifted = gamepkg::simd_u32x4_shl(mixed, 1);
        let carried = gamepkg::simd_u32x4_shr(mixed, 31);
        let rotated = gamepkg::simd_u32x4_or(shifted, carried);
        words[i] = rotated[0];
        words[i + 1] = rotated[1];
        words[i + 2] = rotated[2];
        i += 3;
    }
    if i < 80 {
        words[i] = (words[i - 3] ^ words[i - 8] ^ words[i - 14] ^ words[i - 16]).rotate_left(1);
    }

    let mut a = state[0];
    let mut b = state[1];
    let mut c = state[2];
    let mut d = state[3];
    let mut e = state[4];
    i = 0;
    while i < 80 {
        let f;
        let k;
        if i < 20 {
            f = (b & c) | ((!b) & d);
            k = 0x5a827999u32;
        } else if i < 40 {
            f = b ^ c ^ d;
            k = 0x6ed9eba1u32;
        } else if i < 60 {
            f = (b & c) | (b & d) | (c & d);
            k = 0x8f1bbcdcu32;
        } else {
            f = b ^ c ^ d;
            k = 0xca62c1d6u32;
        }
        let temp = a
            .rotate_left(5)
            .wrapping_add(f)
            .wrapping_add(e)
            .wrapping_add(k)
            .wrapping_add(words[i]);
        e = d;
        d = c;
        c = b.rotate_left(30);
        b = a;
        a = temp;
        i += 1;
    }
    state[0] = state[0].wrapping_add(a);
    state[1] = state[1].wrapping_add(b);
    state[2] = state[2].wrapping_add(c);
    state[3] = state[3].wrapping_add(d);
    state[4] = state[4].wrapping_add(e);
}

pub fn digest(data: &[u8]) -> [u8; 20] {
    let mut state = [
        0x67452301u32,
        0xefcdab89u32,
        0x98badcfeu32,
        0x10325476u32,
        0xc3d2e1f0u32,
    ];
    let mut block = [0u8; 64];
    let mut used = 0usize;
    let mut index = 0usize;
    while index < data.len() {
        block[used] = data[index];
        used += 1;
        if used == 64 {
            compress(&mut state, &block);
            used = 0;
        }
        index += 1;
    }

    let bit_length = (data.len() as u64).wrapping_mul(8);
    block[used] = 0x80;
    used += 1;
    if used > 56 {
        while used < 64 {
            block[used] = 0;
            used += 1;
        }
        compress(&mut state, &block);
        used = 0;
    }
    while used < 56 {
        block[used] = 0;
        used += 1;
    }
    block[56] = (bit_length >> 56) as u8;
    block[57] = (bit_length >> 48) as u8;
    block[58] = (bit_length >> 40) as u8;
    block[59] = (bit_length >> 32) as u8;
    block[60] = (bit_length >> 24) as u8;
    block[61] = (bit_length >> 16) as u8;
    block[62] = (bit_length >> 8) as u8;
    block[63] = bit_length as u8;
    compress(&mut state, &block);

    let mut out = [0u8; 20];
    let mut word = 0usize;
    while word < 5 {
        let bytes = u32::to_be_bytes(state[word]);
        let mut at = 0usize;
        while at < 4 {
            out[word * 4 + at] = bytes[at];
            at += 1;
        }
        word += 1;
    }
    out
}
