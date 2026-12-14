pub const FONT: [u8; 215] = [
    14, 17, 17, 17, 14, 4, 12, 4, 4, 14,
    14, 17, 2, 4, 31, 30, 1, 6, 1, 30,
    2, 6, 10, 31, 2, 31, 16, 30, 1, 30,
    14, 16, 30, 17, 14, 31, 1, 2, 4, 8,
    14, 17, 14, 17, 14, 14, 17, 15, 1, 14,
    14, 17, 31, 17, 17, 30, 17, 30, 17, 30,
    15, 16, 16, 16, 15, 30, 17, 17, 17, 30,
    31, 16, 30, 16, 31, 31, 16, 30, 16, 16,
    15, 16, 23, 17, 15, 17, 17, 31, 17, 17,
    14, 4, 4, 4, 14, 7, 2, 2, 18, 12,
    17, 18, 28, 18, 17, 16, 16, 16, 16, 31,
    17, 27, 21, 17, 17, 17, 25, 21, 19, 17,
    14, 17, 17, 17, 14, 30, 17, 30, 16, 16,
    14, 17, 17, 21, 15, 30, 17, 30, 18, 17,
    15, 16, 14, 1, 30, 31, 4, 4, 4, 4,
    17, 17, 17, 17, 14, 17, 17, 17, 10, 4,
    17, 17, 21, 27, 17, 17, 17, 10, 17, 17,
    17, 10, 4, 4, 4, 31, 2, 4, 8, 31,
    0, 0, 0, 0, 0, 0, 4, 0, 4, 0,
    0, 0, 0, 0, 4, 1, 2, 4, 8, 16,
    0, 0, 14, 0, 0, 4, 4, 4, 0, 4,
    14, 17, 2, 0, 2,
];


use crate::gamepkg;

// 160x144 internal framebuffer, centred into GamePKG's native-services
// viewport with nearest-neighbour sampling.

pub const FB_W: usize = 160;
pub const FB_H: usize = 144;
pub const FB_BYTES: usize = FB_W * FB_H * 4;

fn words_to_bytes(words: [u32; 8]) -> [u8; 32] {
    let mut out = [0u8; 32];
    let mut lane = 0usize;
    while lane < 8 {
        let bytes = u32::to_be_bytes(words[lane]);
        let mut byte = 0usize;
        while byte < 4 {
            out[lane * 4 + byte] = bytes[byte];
            byte += 1;
        }
        lane += 1;
    }
    out
}

pub fn clear(frame: &mut Vec<u8>, rgba: u32) {
    if frame.capacity() < FB_BYTES {
        let mut allocated = Vec::with_capacity(FB_BYTES);
        allocated.resize(FB_BYTES, 0);
        *frame = allocated;
    }
    frame.resize(FB_BYTES, 0);
    let red = ((rgba >> 24) & 0xff) as u8;
    let green = ((rgba >> 16) & 0xff) as u8;
    let blue = ((rgba >> 8) & 0xff) as u8;
    let alpha = (rgba & 0xff) as u8;
    let zero = [0u32; 8];
    let tile = [rgba; 8];
    let mut offset = 0usize;
    while offset + 32 <= FB_BYTES {
        let words = gamepkg::simd_u32x8_add(zero, tile);
        let bytes = words_to_bytes(words);
        let slice = &mut frame[offset..offset + 32];
        slice.copy_from_slice(&bytes);
        offset += 32;
    }
    while offset < FB_BYTES {
        frame[offset] = red;
        frame[offset + 1] = green;
        frame[offset + 2] = blue;
        frame[offset + 3] = alpha;
        offset += 4;
    }
}

pub fn rect(frame: &mut Vec<u8>, x: i32, y: i32, w: i32, h: i32, rgba: u32) {
    let red = ((rgba >> 24) & 0xff) as u8;
    let green = ((rgba >> 16) & 0xff) as u8;
    let blue = ((rgba >> 8) & 0xff) as u8;
    let alpha = (rgba & 0xff) as u8;
    let x0 = if x < 0 { 0 } else { x };
    let y0 = if y < 0 { 0 } else { y };
    let x1 = if x + w > FB_W as i32 { FB_W as i32 } else { x + w };
    let y1 = if y + h > FB_H as i32 { FB_H as i32 } else { y + h };
    let mut row = y0;
    while row < y1 {
        let mut col = x0;
        while col < x1 {
            let offset = ((row as usize) * FB_W + col as usize) * 4;
            frame[offset] = red;
            frame[offset + 1] = green;
            frame[offset + 2] = blue;
            frame[offset + 3] = alpha;
            col += 1;
        }
        row += 1;
    }
}

fn glyph_index(byte: u8) -> Option<usize> {
    if byte >= 0x30 && byte <= 0x39 {
        return Some((byte - 0x30) as usize);
    }
    if byte >= 0x41 && byte <= 0x5a {
        return Some(10 + (byte - 0x41) as usize);
    }
    if byte >= 0x61 && byte <= 0x7a {
        return Some(10 + (byte - 0x61) as usize);
    }
    if byte == 0x20 {
        return Some(36);
    }
    if byte == 0x3a {
        return Some(37);
    }
    if byte == 0x2e {
        return Some(38);
    }
    if byte == 0x2f {
        return Some(39);
    }
    if byte == 0x2d {
        return Some(40);
    }
    if byte == 0x21 {
        return Some(41);
    }
    if byte == 0x3f {
        return Some(42);
    }
    None
}

pub fn glyph(byte: u8, row: usize) -> u8 {
    match glyph_index(byte) {
        Some(index) => FONT[index * 5 + row],
        None => 0,
    }
}

pub fn char_at(frame: &mut Vec<u8>, byte: u8, x: i32, y: i32, scale: i32, rgba: u32) {
    let mut row = 0usize;
    while row < 5 {
        let bits = glyph(byte, row);
        let mut col = 0usize;
        while col < 5 {
            if (bits & (0x10 >> col)) != 0 {
                rect(
                    frame,
                    x + (col as i32) * scale,
                    y + (row as i32) * scale,
                    scale,
                    scale,
                    rgba,
                );
            }
            col += 1;
        }
        row += 1;
    }
}

pub fn text(frame: &mut Vec<u8>, bytes: &[u8], x: i32, y: i32, scale: i32, rgba: u32) {
    let mut cursor = x;
    let mut index = 0usize;
    while index < bytes.len() {
        char_at(frame, bytes[index], cursor, y, scale, rgba);
        cursor += 6 * scale;
        index += 1;
    }
}

pub fn number(frame: &mut Vec<u8>, value: u32, x: i32, y: i32, scale: i32, rgba: u32) {
    let mut buffer = [0u8; 10];
    let mut cursor = 9usize;
    let mut remaining = value;
    loop {
        buffer[cursor] = 0x30 + (remaining % 10) as u8;
        remaining /= 10;
        if cursor == 0 || remaining == 0 {
            break;
        }
        cursor -= 1;
    }
    text(frame, &buffer[cursor..10], x, y, scale, rgba);
}

pub fn show(frame: &[u8]) -> bool {
    let native_image = match gamepkg::image_create(FB_W as u32, FB_H as u32, frame) {
        Ok(value) => value,
        Err(_) => return false,
    };
    let (width, height) = crate::native::viewport();
    if width == 0 || height == 0 {
        let _ = gamepkg::image_release(native_image);
        return false;
    }
    let canvas_w = width as f32;
    let canvas_h = height as f32;
    let scale = (canvas_w / 640.0).min(canvas_h / 480.0);
    let left = (canvas_w - 640.0 * scale) * 0.5;
    let top = (canvas_h - 480.0 * scale) * 0.5;
    let draw = gamepkg::ImageDraw {
        image: native_image,
        rect: [
            left + 80.0 * scale,
            top + 24.0 * scale,
            480.0 * scale,
            432.0 * scale,
        ],
        linear: false,
        shader: None,
    };
    let draws = [draw];
    let submitted = match gamepkg::present(0x10171dff, &draws) {
        Ok(()) => true,
        Err(_) => false,
    };
    let _ = gamepkg::image_release(native_image);
    submitted
}
