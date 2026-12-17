// Backtick (`) stats overlay rendered into a crisp RGBA8 buffer composited
// on top of the game frame via `gamepkg::present`.
//
// Lines:
//   "<ms>.<tenths>MS <fps>FPS"
//   "BANK <bb> F <frame>"
//   "INT <iw>X<ih> <scale>X"
//   "WIN <win_w>X<win_h>"

pub struct OverlayStats {
    pub frame_ms_tenths: u32,
    pub fps: u32,
    pub rom_bank: u8,
    pub frame: u64,
    pub scale: u32,
    pub internal_w: u32,
    pub internal_h: u32,
    pub win_w: u32,
    pub win_h: u32,
}

pub const OVERLAY_W: usize = 216;
pub const OVERLAY_H: usize = 60;
pub const OVERLAY_BYTES: usize = OVERLAY_W * OVERLAY_H * 4;

const TEXT_X: usize = 6;
const TEXT_Y: usize = 6;
const CHAR_W: usize = 8;
const LINE_H: usize = 13;
const PIXEL: usize = 2;

fn glyph_rows(ch: u8) -> [u8; 5] {
    match ch {
        b'0' => [0b111, 0b101, 0b101, 0b101, 0b111],
        b'1' => [0b010, 0b110, 0b010, 0b010, 0b111],
        b'2' => [0b111, 0b001, 0b111, 0b100, 0b111],
        b'3' => [0b111, 0b001, 0b111, 0b001, 0b111],
        b'4' => [0b101, 0b101, 0b111, 0b001, 0b001],
        b'5' => [0b111, 0b100, 0b111, 0b001, 0b111],
        b'6' => [0b111, 0b100, 0b111, 0b101, 0b111],
        b'7' => [0b111, 0b001, 0b010, 0b010, 0b010],
        b'8' => [0b111, 0b101, 0b111, 0b101, 0b111],
        b'9' => [0b111, 0b101, 0b111, 0b001, 0b111],
        b'A' => [0b010, 0b101, 0b111, 0b101, 0b101],
        b'B' => [0b110, 0b101, 0b110, 0b101, 0b110],
        b'C' => [0b011, 0b100, 0b100, 0b100, 0b011],
        b'D' => [0b110, 0b101, 0b101, 0b101, 0b110],
        b'E' => [0b111, 0b100, 0b110, 0b100, 0b111],
        b'F' => [0b111, 0b100, 0b110, 0b100, 0b100],
        b'G' => [0b011, 0b100, 0b101, 0b101, 0b011],
        b'H' => [0b101, 0b101, 0b111, 0b101, 0b101],
        b'I' => [0b111, 0b010, 0b010, 0b010, 0b111],
        b'J' => [0b001, 0b001, 0b001, 0b101, 0b010],
        b'K' => [0b101, 0b101, 0b110, 0b101, 0b101],
        b'L' => [0b100, 0b100, 0b100, 0b100, 0b111],
        b'M' => [0b101, 0b111, 0b111, 0b101, 0b101],
        b'N' => [0b101, 0b111, 0b101, 0b101, 0b101],
        b'O' => [0b010, 0b101, 0b101, 0b101, 0b010],
        b'P' => [0b110, 0b101, 0b110, 0b100, 0b100],
        b'Q' => [0b010, 0b101, 0b101, 0b010, 0b001],
        b'R' => [0b110, 0b101, 0b110, 0b101, 0b101],
        b'S' => [0b011, 0b100, 0b010, 0b001, 0b110],
        b'T' => [0b111, 0b010, 0b010, 0b010, 0b010],
        b'U' => [0b101, 0b101, 0b101, 0b101, 0b111],
        b'V' => [0b101, 0b101, 0b101, 0b101, 0b010],
        b'W' => [0b101, 0b101, 0b111, 0b111, 0b101],
        b'X' => [0b101, 0b101, 0b010, 0b101, 0b101],
        b'Y' => [0b101, 0b101, 0b010, 0b010, 0b010],
        b'Z' => [0b111, 0b001, 0b010, 0b100, 0b111],
        b'.' => [0b000, 0b000, 0b000, 0b000, 0b010],
        b':' => [0b000, 0b010, 0b000, 0b010, 0b000],
        b'/' => [0b001, 0b001, 0b010, 0b100, 0b100],
        b'-' => [0b000, 0b000, 0b111, 0b000, 0b000],
        b'!' => [0b010, 0b010, 0b010, 0b000, 0b010],
        _ => [0b000, 0b000, 0b000, 0b000, 0b000],
    }
}

pub fn push_u64(buf: &mut [u8; 64], mut len: usize, mut value: u64) -> usize {
    let mut digits = [0u8; 20];
    let mut n = 0usize;
    if value == 0 {
        digits[0] = b'0';
        n = 1;
    } else {
        while value > 0 {
            digits[n] = b'0' + (value % 10) as u8;
            value /= 10;
            n += 1;
        }
    }
    while n > 0 {
        n -= 1;
        if len < buf.len() {
            buf[len] = digits[n];
            len += 1;
        }
    }
    len
}

pub fn push_hex8(buf: &mut [u8; 64], mut len: usize, val: u8) -> usize {
    let hex = b"0123456789ABCDEF";
    if len < buf.len() {
        buf[len] = hex[((val >> 4) & 0x0F) as usize];
        len += 1;
    }
    if len < buf.len() {
        buf[len] = hex[(val & 0x0F) as usize];
        len += 1;
    }
    len
}

pub fn push_bytes(buf: &mut [u8; 64], mut len: usize, text: &[u8]) -> usize {
    let mut i = 0usize;
    while i < text.len() {
        if len < buf.len() {
            buf[len] = text[i];
            len += 1;
        }
        i += 1;
    }
    len
}

fn fill_px(rgba: &mut [u8], w: usize, h: usize, x: usize, y: usize, r: u8, g: u8, b: u8, a: u8) {
    if x >= w || y >= h {
        return;
    }
    let off = (y * w + x) * 4;
    if off + 3 < rgba.len() {
        rgba[off] = r;
        rgba[off + 1] = g;
        rgba[off + 2] = b;
        rgba[off + 3] = a;
    }
}

pub fn draw_text_in(
    rgba: &mut [u8],
    w: usize,
    h: usize,
    x: usize,
    y: usize,
    text: &[u8],
    r: u8,
    g: u8,
    b: u8,
) {
    let mut i = 0usize;
    while i < text.len() {
        let rows = glyph_rows(text[i]);
        let cx = x + i * CHAR_W;
        let mut row = 0usize;
        while row < 5 {
            let mut col = 0usize;
            while col < 3 {
                if (rows[row] & (0b100 >> col)) != 0 {
                    let px = cx + col * PIXEL;
                    let py = y + row * PIXEL;
                    let mut dy = 0usize;
                    while dy < PIXEL {
                        let mut dx = 0usize;
                        while dx < PIXEL {
                            fill_px(rgba, w, h, px + dx, py + dy, r, g, b, 255);
                            dx += 1;
                        }
                        dy += 1;
                    }
                }
                col += 1;
            }
            row += 1;
        }
        i += 1;
    }
}

pub fn render_overlay_rgba(stats: &OverlayStats, rgba: &mut [u8]) {
    if rgba.len() < OVERLAY_BYTES {
        return;
    }
    let mut y = 0usize;
    while y < OVERLAY_H {
        let mut x = 0usize;
        while x < OVERLAY_W {
            let border = x == 0 || y == 0 || x + 1 == OVERLAY_W || y + 1 == OVERLAY_H;
            if border {
                fill_px(rgba, OVERLAY_W, OVERLAY_H, x, y, 248, 200, 56, 230);
            } else {
                fill_px(rgba, OVERLAY_W, OVERLAY_H, x, y, 10, 12, 16, 215);
            }
            x += 1;
        }
        y += 1;
    }

    let mut line = [0u8; 64];
    let mut len = 0usize;
    len = push_u64(&mut line, len, (stats.frame_ms_tenths / 10) as u64);
    len = push_bytes(&mut line, len, b".");
    len = push_u64(&mut line, len, (stats.frame_ms_tenths % 10) as u64);
    len = push_bytes(&mut line, len, b"MS ");
    len = push_u64(&mut line, len, stats.fps as u64);
    len = push_bytes(&mut line, len, b"FPS");
    draw_text_in(rgba, OVERLAY_W, OVERLAY_H, TEXT_X, TEXT_Y, &line[..len], 248, 224, 72);

    let mut line2 = [0u8; 64];
    let mut len2 = 0usize;
    len2 = push_bytes(&mut line2, len2, b"BANK ");
    len2 = push_hex8(&mut line2, len2, stats.rom_bank);
    len2 = push_bytes(&mut line2, len2, b" F ");
    len2 = push_u64(&mut line2, len2, stats.frame);
    draw_text_in(rgba, OVERLAY_W, OVERLAY_H, TEXT_X, TEXT_Y + LINE_H, &line2[..len2], 120, 240, 180);

    let mut line3 = [0u8; 64];
    let mut len3 = 0usize;
    len3 = push_bytes(&mut line3, len3, b"INT ");
    len3 = push_u64(&mut line3, len3, stats.internal_w as u64);
    len3 = push_bytes(&mut line3, len3, b"X");
    len3 = push_u64(&mut line3, len3, stats.internal_h as u64);
    len3 = push_bytes(&mut line3, len3, b" ");
    len3 = push_u64(&mut line3, len3, stats.scale as u64);
    len3 = push_bytes(&mut line3, len3, b"X");
    draw_text_in(rgba, OVERLAY_W, OVERLAY_H, TEXT_X, TEXT_Y + 2 * LINE_H, &line3[..len3], 224, 224, 224);

    let mut line4 = [0u8; 64];
    let mut len4 = 0usize;
    len4 = push_bytes(&mut line4, len4, b"WIN ");
    len4 = push_u64(&mut line4, len4, stats.win_w as u64);
    len4 = push_bytes(&mut line4, len4, b"X");
    len4 = push_u64(&mut line4, len4, stats.win_h as u64);
    draw_text_in(rgba, OVERLAY_W, OVERLAY_H, TEXT_X, TEXT_Y + 3 * LINE_H, &line4[..len4], 224, 224, 224);
}
