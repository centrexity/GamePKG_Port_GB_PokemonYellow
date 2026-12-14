// Tile-based 2bpp decoding used by the ROM extractor. Pixel order matches
// ImageWriter.decode2bpp from gen1recomp.

fn image_shade(shade: usize) -> u8 {
    if shade == 0 {
        255u8
    } else if shade == 1 {
        170u8
    } else if shade == 2 {
        85u8
    } else {
        0u8
    }
}

pub fn image_decode_2bpp(raw: &[u8], width: usize, height: usize, transparent: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(width * height * 4);
    out.resize(width * height * 4, 0u8);
    let tiles_per_row = width / 8;
    let tile_count = raw.len() / 16;
    let mut tile = 0usize;
    while tile < tile_count {
        let tile_x = (tile % tiles_per_row) * 8;
        let tile_y = (tile / tiles_per_row) * 8;
        let mut y = 0usize;
        while y < 8 {
            let low = raw[tile * 16 + y * 2];
            let high = raw[tile * 16 + y * 2 + 1];
            let mut x = 0usize;
            while x < 8 {
                let shift = 7 - x;
                let shade = ((high >> shift) & 1) as usize * 2 + ((low >> shift) & 1) as usize;
                let color = image_shade(shade);
                let pixel = ((tile_y + y) * width + tile_x + x) * 4;
                out[pixel] = color;
                out[pixel + 1] = color;
                out[pixel + 2] = color;
                if transparent && shade == 0 {
                    out[pixel + 3] = 0u8;
                } else {
                    out[pixel + 3] = 255u8;
                }
                x += 1;
            }
            y += 1;
        }
        tile += 1;
    }
    out
}

pub fn image_decode_1bpp_mask(raw: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(width * height * 4);
    out.resize(width * height * 4, 0u8);
    let tiles_per_row = width / 8;
    let tile_count = raw.len() / 8;
    let mut tile = 0usize;
    while tile < tile_count {
        let tile_x = (tile % tiles_per_row) * 8;
        let tile_y = (tile / tiles_per_row) * 8;
        let mut y = 0usize;
        while y < 8 {
            let row = raw[tile * 8 + y];
            let mut x = 0usize;
            while x < 8 {
                let shift = 7 - x;
                if row & (1u8 << shift) != 0 {
                    let pixel = ((tile_y + y) * width + tile_x + x) * 4;
                    out[pixel + 3] = 255u8;
                }
                x += 1;
            }
            y += 1;
        }
        tile += 1;
    }
    out
}

pub fn image_decode_1bpp(
    raw: &[u8],
    width: usize,
    height: usize,
    transparent: bool,
) -> Vec<u8> {
    let mut out = Vec::with_capacity(width * height * 4);
    out.resize(width * height * 4, 0u8);
    let tiles_per_row = width / 8;
    let tile_count = raw.len() / 8;
    let mut tile = 0usize;
    while tile < tile_count {
        let tile_x = (tile % tiles_per_row) * 8;
        let tile_y = (tile / tiles_per_row) * 8;
        let mut y = 0usize;
        while y < 8 {
            let row = raw[tile * 8 + y];
            let mut x = 0usize;
            while x < 8 {
                let filled = row & (1u8 << (7 - x)) != 0;
                let pixel = ((tile_y + y) * width + tile_x + x) * 4;
                let shade = if filled { 0u8 } else { 255u8 };
                out[pixel] = shade;
                out[pixel + 1] = shade;
                out[pixel + 2] = shade;
                if transparent && !filled {
                    out[pixel + 3] = 0u8;
                } else {
                    out[pixel + 3] = 255u8;
                }
                x += 1;
            }
            y += 1;
        }
        tile += 1;
    }
    out
}

fn image_matte_add(
    pixels: &[u8],
    seen: &mut [bool],
    queue_x: &mut Vec<usize>,
    queue_y: &mut Vec<usize>,
    queue_len: &mut usize,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
) {
    if x >= width || y >= height {
        return;
    }
    let key = y * width + x;
    if seen[key] {
        return;
    }
    let at = key * 4;
    if pixels[at] == 255
        && pixels[at + 1] == 255
        && pixels[at + 2] == 255
        && pixels[at + 3] == 255
    {
        seen[key] = true;
        queue_x[*queue_len] = x;
        queue_y[*queue_len] = y;
        *queue_len += 1;
    }
}

pub fn image_matte_color0(pixels: &mut [u8], width: usize, height: usize) {
    let mut seen = Vec::with_capacity(width * height);
    seen.resize(width * height, false);
    let mut queue_x = Vec::with_capacity(width * height);
    queue_x.resize(width * height, 0usize);
    let mut queue_y = Vec::with_capacity(width * height);
    queue_y.resize(width * height, 0usize);
    let mut queue_len = 0usize;
    let mut head = 0usize;

    let mut x = 0usize;
    while x < width {
        image_matte_add(pixels, &mut seen, &mut queue_x, &mut queue_y,
            &mut queue_len, x, 0, width, height);
        image_matte_add(
            pixels,
            &mut seen,
            &mut queue_x,
            &mut queue_y,
            &mut queue_len,
            x,
            height - 1,
            width,
            height,
        );
        x += 1;
    }
    let mut y = 0usize;
    while y < height {
        image_matte_add(pixels, &mut seen, &mut queue_x, &mut queue_y,
            &mut queue_len, 0, y, width, height);
        image_matte_add(
            pixels,
            &mut seen,
            &mut queue_x,
            &mut queue_y,
            &mut queue_len,
            width - 1,
            y,
            width,
            height,
        );
        y += 1;
    }

    while head < queue_len {
        let current_x = queue_x[head];
        let current_y = queue_y[head];
        head += 1;
        let key = current_y * width + current_x;
        pixels[key * 4 + 3] = 0;
        if current_x > 0 {
            image_matte_add(
                pixels,
                &mut seen,
                &mut queue_x,
                &mut queue_y,
            &mut queue_len,
                current_x - 1,
                current_y,
                width,
                height,
            );
        }
        if current_x + 1 < width {
            image_matte_add(
                pixels,
                &mut seen,
                &mut queue_x,
                &mut queue_y,
            &mut queue_len,
                current_x + 1,
                current_y,
                width,
                height,
            );
        }
        if current_y > 0 {
            image_matte_add(
                pixels,
                &mut seen,
                &mut queue_x,
                &mut queue_y,
            &mut queue_len,
                current_x,
                current_y - 1,
                width,
                height,
            );
        }
        if current_y + 1 < height {
            image_matte_add(
                pixels,
                &mut seen,
                &mut queue_x,
                &mut queue_y,
            &mut queue_len,
                current_x,
                current_y + 1,
                width,
                height,
            );
        }
    }
}

pub fn image_apply_title_obp0(pixels: &mut [u8]) {
    let mut index = 0usize;
    while index + 3 < pixels.len() {
        if pixels[index + 3] != 0 && pixels[index] >= 165 && pixels[index] <= 175 {
            pixels[index] = 255u8;
            pixels[index + 1] = 255u8;
            pixels[index + 2] = 255u8;
        }
        index += 4;
    }
}

pub fn image_columns_to_rows(
    raw: &[u8],
    tiles_wide: usize,
    tiles_high: usize,
    bytes_per_tile: usize,
) -> Vec<u8> {
    let mut out = Vec::with_capacity(tiles_wide * tiles_high * bytes_per_tile);
    out.resize(tiles_wide * tiles_high * bytes_per_tile, 0u8);
    let mut target_y = 0usize;
    while target_y < tiles_high {
        let mut target_x = 0usize;
        while target_x < tiles_wide {
            let source = (target_x * tiles_high + target_y) * bytes_per_tile;
            let target = (target_y * tiles_wide + target_x) * bytes_per_tile;
            let mut offset = 0usize;
            while offset < bytes_per_tile {
                out[target + offset] = raw[source + offset];
                offset += 1;
            }
            target_x += 1;
        }
        target_y += 1;
    }
    out
}

pub fn image_blit_sprite(
    target: &mut [u8],
    target_width: usize,
    target_height: usize,
    source: &[u8],
    source_width: usize,
    target_x: i32,
    target_y: i32,
    source_x: usize,
    source_y: usize,
    width: usize,
    height: usize,
    flip_x: bool,
) {
    let mut row = 0usize;
    while row < height {
        let mut column = 0usize;
        while column < width {
            let sample_x = if flip_x {
                source_x + width - 1 - column
            } else {
                source_x + column
            };
            let from = ((source_y + row) * source_width + sample_x) * 4;
            if source[from + 3] != 0 {
                let to_x = target_x + column as i32;
                let to_y = target_y + row as i32;
                if to_x >= 0 && to_y >= 0 && (to_x as usize) < target_width && (to_y as usize) < target_height {
                    let to = ((to_y as usize) * target_width + to_x as usize) * 4;
                    let mut channel = 0usize;
                    while channel < 4 {
                        target[to + channel] = source[from + channel];
                        channel += 1;
                    }
                }
            }
            column += 1;
        }
        row += 1;
    }
}

pub fn image_blank_rgba(width: usize, height: usize, r: u8, g: u8, b: u8, a: u8) -> Vec<u8> {
    let mut out = Vec::with_capacity(width * height * 4);
    out.resize(width * height * 4, 0u8);
    let mut pixel = 0usize;
    while pixel < width * height {
        out[pixel * 4] = r;
        out[pixel * 4 + 1] = g;
        out[pixel * 4 + 2] = b;
        out[pixel * 4 + 3] = a;
        pixel += 1;
    }
    out
}

pub fn image_blit(
    target: &mut [u8],
    target_width: usize,
    source: &[u8],
    source_width: usize,
    target_x: usize,
    target_y: usize,
    source_x: usize,
    source_y: usize,
    width: usize,
    height: usize,
    flip_x: bool,
) {
    let mut row = 0usize;
    while row < height {
        let mut column = 0usize;
        while column < width {
            let sample_x = if flip_x {
                source_x + width - 1 - column
            } else {
                source_x + column
            };
            let from = ((source_y + row) * source_width + sample_x) * 4;
            let to = ((target_y + row) * target_width + target_x + column) * 4;
            let mut channel = 0usize;
            while channel < 4 {
                target[to + channel] = source[from + channel];
                channel += 1;
            }
            column += 1;
        }
        row += 1;
    }
}

pub fn image_write_pixels(
    grant: u64,
    relative: &str,
    pixels: &[u8],
    width: usize,
    height: usize,
) -> bool {
    let encoded = crate::png::png_encode(width, height, pixels);
    crate::cache::cache_write(grant, relative, &encoded)
}

pub fn image_write_2bpp_transparent(
    grant: u64,
    relative: &str,
    raw: &[u8],
    width: usize,
    height: usize,
) -> bool {
    let pixels = image_decode_2bpp(raw, width, height, true);
    image_write_pixels(grant, relative, &pixels, width, height)
}

pub fn image_write_2bpp(
    grant: u64,
    relative: &str,
    raw: &[u8],
    width: usize,
    height: usize,
) -> bool {
    let pixels = image_decode_2bpp(raw, width, height, false);
    let encoded = crate::png::png_encode(width, height, &pixels);
    crate::cache::cache_write(grant, relative, &encoded)
}
