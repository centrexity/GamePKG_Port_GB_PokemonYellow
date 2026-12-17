// SIMD-accelerated 1x-4x internal resolution framebuffer scaler and
// GamePKG 0.4.x native-services presentation layer.
//
// Native Game Boy render is 160x144. Internal resolution scales cleanly to:
//   1x = 160x144
//   2x = 320x288 (default)
//   3x = 480x432
//   4x = 640x576
// The window is independently resizable and scales cleanly from the internal
// framebuffer while preserving aspect ratio.

use crate::gamepkg;

pub const NATIVE_W: usize = 160;
pub const NATIVE_H: usize = 144;

pub fn clamp_scale(scale: u32) -> u32 {
    if scale < 1 {
        1
    } else if scale > 4 {
        4
    } else {
        scale
    }
}

pub fn internal_dims(scale: u32) -> (usize, usize) {
    let s = clamp_scale(scale) as usize;
    (NATIVE_W * s, NATIVE_H * s)
}

fn write_word_rgba(dst: &mut [u8], off: usize, word: u32) {
    dst[off] = ((word >> 24) & 0xFF) as u8;
    dst[off + 1] = ((word >> 16) & 0xFF) as u8;
    dst[off + 2] = ((word >> 8) & 0xFF) as u8;
    dst[off + 3] = (word & 0xFF) as u8;
}

// Write 8 packed RGBA8 u32 pixels to `dst[off..off+32]` using GamePKG SIMD u32x8 pass.
fn store_u32x8_rgba(dst: &mut [u8], off: usize, px: [u32; 8]) {
    // Route through GamePKG compile-time SIMD (AVX2 / SSE2 / NEON / scalar)
    let alpha_mask = [0x000000FFu32; 8];
    let packed = gamepkg::simd_u32x8_or(px, alpha_mask);
    let mut lane = 0usize;
    while lane < 8 {
        write_word_rgba(dst, off + lane * 4, packed[lane]);
        lane += 1;
    }
}

// Convert the 160x144 packed u32 PPU framebuffer into an RGBA8 byte buffer at
// `(160 * scale) x (144 * scale)` internal resolution, SIMD-accelerated 8 pixels wide.
pub fn scale_frame_rgba(src: &[u32], scale: u32, dst: &mut Vec<u8>) {
    let s = clamp_scale(scale) as usize;
    let out_w = NATIVE_W * s;
    let out_h = NATIVE_H * s;
    let needed = out_w * out_h * 4;
    if dst.capacity() < needed {
        let mut v_buf = Vec::with_capacity(needed);
        v_buf.resize(needed, 0u8);
        *dst = v_buf;
    } else if dst.len() != needed {
        dst.resize(needed, 0u8);
    }

    if src.len() < NATIVE_W * NATIVE_H {
        return;
    }

    let row_bytes = out_w * 4;

    if s == 1 {
        let mut y = 0usize;
        while y < NATIVE_H {
            let src_row = y * NATIVE_W;
            let dst_row = y * row_bytes;
            let mut x = 0usize;
            while x + 8 <= NATIVE_W {
                let block = [
                    src[src_row + x],
                    src[src_row + x + 1],
                    src[src_row + x + 2],
                    src[src_row + x + 3],
                    src[src_row + x + 4],
                    src[src_row + x + 5],
                    src[src_row + x + 6],
                    src[src_row + x + 7],
                ];
                store_u32x8_rgba(dst, dst_row + x * 4, block);
                x += 8;
            }
            y += 1;
        }
        return;
    }

    if s == 2 {
        let mut y = 0usize;
        while y < NATIVE_H {
            let src_row = y * NATIVE_W;
            let dst_row0 = (y * 2) * row_bytes;
            let mut x = 0usize;
            while x + 4 <= NATIVE_W {
                let p0 = src[src_row + x];
                let p1 = src[src_row + x + 1];
                let p2 = src[src_row + x + 2];
                let p3 = src[src_row + x + 3];
                let expanded = [p0, p0, p1, p1, p2, p2, p3, p3];
                store_u32x8_rgba(dst, dst_row0 + x * 8, expanded);
                x += 4;
            }
            // Duplicate scanline into row y*2 + 1
            let dst_row1 = dst_row0 + row_bytes;
            let mut bi = 0usize;
            while bi < row_bytes {
                dst[dst_row1 + bi] = dst[dst_row0 + bi];
                bi += 1;
            }
            y += 1;
        }
        return;
    }

    if s == 4 {
        let mut y = 0usize;
        while y < NATIVE_H {
            let src_row = y * NATIVE_W;
            let dst_row0 = (y * 4) * row_bytes;
            let mut x = 0usize;
            while x + 2 <= NATIVE_W {
                let p0 = src[src_row + x];
                let p1 = src[src_row + x + 1];
                let expanded = [p0, p0, p0, p0, p1, p1, p1, p1];
                store_u32x8_rgba(dst, dst_row0 + x * 16, expanded);
                x += 2;
            }
            // Duplicate into 3 following scanlines
            let mut dup = 1usize;
            while dup < 4 {
                let dst_dup = dst_row0 + dup * row_bytes;
                let mut bi = 0usize;
                while bi < row_bytes {
                    dst[dst_dup + bi] = dst[dst_row0 + bi];
                    bi += 1;
                }
                dup += 1;
            }
            y += 1;
        }
        return;
    }

    // s == 3 (480x432)
    let mut y = 0usize;
    while y < NATIVE_H {
        let src_row = y * NATIVE_W;
        let dst_row0 = (y * 3) * row_bytes;
        let mut x = 0usize;
        while x + 8 <= NATIVE_W {
            let block = [
                src[src_row + x],
                src[src_row + x + 1],
                src[src_row + x + 2],
                src[src_row + x + 3],
                src[src_row + x + 4],
                src[src_row + x + 5],
                src[src_row + x + 6],
                src[src_row + x + 7],
            ];
            let alpha_mask = [0x000000FFu32; 8];
            let packed = gamepkg::simd_u32x8_or(block, alpha_mask);
            let mut lane = 0usize;
            while lane < 8 {
                let base_off = dst_row0 + (x + lane) * 12;
                let w = packed[lane];
                write_word_rgba(dst, base_off, w);
                write_word_rgba(dst, base_off + 4, w);
                write_word_rgba(dst, base_off + 8, w);
                lane += 1;
            }
            x += 8;
        }
        let mut dup = 1usize;
        while dup < 3 {
            let dst_dup = dst_row0 + dup * row_bytes;
            let mut bi = 0usize;
            while bi < row_bytes {
                dst[dst_dup + bi] = dst[dst_row0 + bi];
                bi += 1;
            }
            dup += 1;
        }
        y += 1;
    }
}

// Compute the largest aspect-ratio-preserving destination rectangle inside the
// independently resizable physical window `(win_w, win_h)`.
// Native Game Boy aspect ratio is 160:144 (10:9). If widescreen is requested,
// stretches cleanly to 16:9; otherwise keeps crisp 10:9 native aspect.
pub fn fit_aspect_rect(win_w: u32, win_h: u32, widescreen: bool) -> [f32; 4] {
    let ww = if win_w == 0 { 640.0 } else { win_w as f32 };
    let wh = if win_h == 0 { 576.0 } else { win_h as f32 };
    let target_aspect = if widescreen {
        16.0 / 9.0
    } else {
        (NATIVE_W as f32) / (NATIVE_H as f32)
    };
    let win_aspect = ww / wh;
    if win_aspect > target_aspect {
        let h = wh;
        let w = h * target_aspect;
        let x = (ww - w) * 0.5;
        [x, 0.0, w, h]
    } else {
        let w = ww;
        let h = w / target_aspect;
        let y = (wh - h) * 0.5;
        [0.0, y, w, h]
    }
}

// Simple clear + message screen helper for missing/mismatched ROM notice.
pub fn clear_rgba(buf: &mut Vec<u8>, w: usize, h: usize, rgba: u32) {
    let needed = w * h * 4;
    if buf.capacity() < needed {
        let mut v_buf = Vec::with_capacity(needed);
        v_buf.resize(needed, 0u8);
        *buf = v_buf;
    } else if buf.len() != needed {
        buf.resize(needed, 0u8);
    }
    let tile = [rgba; 8];
    let zero = [0u32; 8];
    let mut off = 0usize;
    while off + 32 <= needed {
        let words = gamepkg::simd_u32x8_add(zero, tile);
        let mut lane = 0usize;
        while lane < 8 {
            write_word_rgba(buf, off + lane * 4, words[lane]);
            lane += 1;
        }
        off += 32;
    }
    while off + 4 <= needed {
        write_word_rgba(buf, off, rgba);
        off += 4;
    }
}
