// Minimal PNG encoder using stored (uncompressed) zlib blocks. The generated
// cache images only need to be decodable by the Rust importer; this avoids
// guest intrinsics, native libraries and Cargo dependencies.

fn png_crc_byte(crc: u32, byte: u8) -> u32 {
    let mut value = crc ^ byte as u32;
    let mut shift = 0usize;
    while shift < 8 {
        if (value & 1) != 0 {
            value = (value >> 1) ^ 0xedb88320;
        } else {
            value >>= 1;
        }
        shift += 1;
    }
    value
}

fn png_crc(bytes: &[u8]) -> u32 {
    let mut value = 0xffffffffu32;
    let mut index = 0usize;
    while index < bytes.len() {
        value = png_crc_byte(value, bytes[index]);
        index += 1;
    }
    !value
}

fn png_be32(out: &mut Vec<u8>, value: u32) {
    png_push(out, (value >> 24) as u8);
    png_push(out, (value >> 16) as u8);
    png_push(out, (value >> 8) as u8);
    png_push(out, value as u8);
}

fn png_push(out: &mut Vec<u8>, byte: u8) {
    let index = out.len();
    out.resize(index + 1, 0u8);
    out[index] = byte;
}

fn png_chunk(out: &mut Vec<u8>, label: &[u8], payload: &[u8]) {
    png_be32(out, payload.len() as u32);
    let mut crc_input = Vec::with_capacity(4 + payload.len());
    crc_input.resize(4 + payload.len(), 0u8);
    let mut index = 0usize;
    while index < 4 {
        crc_input[index] = label[index];
        index += 1;
    }
    index = 0;
    while index < payload.len() {
        crc_input[4 + index] = payload[index];
        index += 1;
    }
    let mut index = 0usize;
    while index < 4 {
        png_push(out, label[index]);
        index += 1;
    }
    index = 0;
    while index < payload.len() {
        png_push(out, payload[index]);
        index += 1;
    }
    png_be32(out, png_crc(&crc_input));
}

fn png_adler(raw: &[u8]) -> u32 {
    let mut a = 1u32;
    let mut b = 0u32;
    let mut index = 0usize;
    while index < raw.len() {
        a = (a + raw[index] as u32) % 65521;
        b = (b + a) % 65521;
        index += 1;
    }
    (b << 16) | a
}

fn png_zlib_stored(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(raw.len() + raw.len() / 65535 * 5 + 6);
    out.resize(0, 0u8);
    png_push(&mut out, 0x78);
    png_push(&mut out, 0x01);
    let mut offset = 0usize;
    while offset < raw.len() {
        let remaining = raw.len() - offset;
        let take = if remaining > 65535 { 65535usize } else { remaining };
        let final_block = if offset + take == raw.len() { 1u8 } else { 0u8 };
        png_push(&mut out, final_block);
        png_push(&mut out, take as u8);
        png_push(&mut out, (take >> 8) as u8);
        let inverse = !take;
        png_push(&mut out, inverse as u8);
        png_push(&mut out, (inverse >> 8) as u8);
        let mut index = 0usize;
        while index < take {
            png_push(&mut out, raw[offset + index]);
            index += 1;
        }
        offset += take;
    }
    png_be32(&mut out, png_adler(raw));
    out
}

pub fn png_encode(width: usize, height: usize, rgba: &[u8]) -> Vec<u8> {
    let row_bytes = width * 4;
    let mut scanlines = Vec::with_capacity((row_bytes + 1) * height);
    scanlines.resize((row_bytes + 1) * height, 0u8);
    let mut y = 0usize;
    while y < height {
        scanlines[y * (row_bytes + 1)] = 0u8;
        let mut x = 0usize;
        while x < row_bytes {
            scanlines[y * (row_bytes + 1) + 1 + x] = rgba[y * row_bytes + x];
            x += 1;
        }
        y += 1;
    }
    let compressed = png_zlib_stored(&scanlines);
    let mut out = Vec::with_capacity(compressed.len() + 128);
    out.resize(8, 0u8);
    out[0] = 0x89;
    out[1] = b'P';
    out[2] = b'N';
    out[3] = b'G';
    out[4] = 0x0d;
    out[5] = 0x0a;
    out[6] = 0x1a;
    out[7] = 0x0a;
    let mut header = Vec::with_capacity(13);
    header.resize(13, 0u8);
    header[0] = (width >> 24) as u8;
    header[1] = (width >> 16) as u8;
    header[2] = (width >> 8) as u8;
    header[3] = width as u8;
    header[4] = (height >> 24) as u8;
    header[5] = (height >> 16) as u8;
    header[6] = (height >> 8) as u8;
    header[7] = height as u8;
    header[8] = 8u8;
    header[9] = 6u8;
    png_chunk(&mut out, b"IHDR", &header);
    png_chunk(&mut out, b"IDAT", &compressed);
    png_chunk(&mut out, b"IEND", &[]);
    out
}
