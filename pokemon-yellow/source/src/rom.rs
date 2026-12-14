// ROM verification for the player-supplied Yellow dump. The bytes arrive from
// GamePKG's native ROM grant; no ROM data is bundled with the package.

pub const YELLOW_SHA1: [u8; 20] = [
    0xcc, 0x7d, 0x03, 0x26, 0x2e, 0xbf, 0xaf, 0x2f, 0x06, 0x77, 0x2c, 0x1a, 0x48, 0x0c, 0x7d,
    0x9d, 0x5f, 0x4a, 0x38, 0xe1,
];

fn rom_offset(bank: usize, address: usize) -> usize {
    if bank == 0 {
        address
    } else {
        bank * 0x4000 + address - 0x4000
    }
}

pub fn rom_byte(rom_data: &[u8], bank: usize, address: usize) -> u8 {
    let at = rom_offset(bank, address);
    if at < rom_data.len() {
        rom_data[at]
    } else {
        0
    }
}

pub fn rom_word(rom_data: &[u8], bank: usize, address: usize) -> usize {
    rom_byte(rom_data, bank, address) as usize
        + (rom_byte(rom_data, bank, address + 1) as usize) * 0x100
}

pub fn rom_slice(rom_data: &[u8], bank: usize, address: usize, length: usize) -> Vec<u8> {
    let at = rom_offset(bank, address);
    let mut out = Vec::with_capacity(length);
    out.resize(length, 0u8);
    let mut index = 0usize;
    while index < length && at + index < rom_data.len() {
        out[index] = rom_data[at + index];
        index += 1;
    }
    out
}

pub fn rom_read_terminated(rom_data: &[u8], bank: usize, address: usize, terminator: u8) -> Vec<u8> {
    let mut out = Vec::with_capacity(256);
    out.resize(0, 0u8);
    let mut cursor = address;
    let mut count = 0usize;
    while count < 256 {
        let byte = rom_byte(rom_data, bank, cursor);
        if byte == terminator {
            break;
        }
        let index = out.len();
        out.resize(index + 1, 0u8);
        out[index] = byte;
        cursor += 1;
        count += 1;
    }
    out
}

struct PicBitReader<'a> {
    data: &'a [u8],
    byte: usize,
    bit: usize,
}

fn rom_pic_read(reader: &mut PicBitReader, count: usize) -> Option<usize> {
    let mut value = 0usize;
    let mut bits_read = 0usize;
    while bits_read < count {
        if reader.byte >= reader.data.len() {
            return None;
        }
        let byte = reader.data[reader.byte] as usize;
        value = value * 2 + ((byte >> reader.bit) & 1);
        if reader.bit == 0 {
            reader.byte += 1;
            reader.bit = 7;
        } else {
            reader.bit -= 1;
        }
        bits_read += 1;
    }
    Some(value)
}

fn rom_fill_pic_plane(reader: &mut PicBitReader, width: usize) -> Option<Vec<usize>> {
    let mut mode = rom_pic_read(reader, 1)?;
    let group_count = width * width * 0x20;
    let mut groups = Vec::with_capacity(group_count);
    groups.resize(group_count, 0usize);
    let mut group_len = 0usize;
    while group_len < group_count {
        if mode != 0 {
            loop {
                let group = rom_pic_read(reader, 2)?;
                if group == 0 {
                    break;
                }
                groups[group_len] = group;
                group_len += 1;
                if group_len >= group_count {
                    break;
                }
            }
        } else {
            let mut prefix = 0usize;
            loop {
                let bit_state = rom_pic_read(reader, 1)?;
                if bit_state == 0 {
                    break;
                }
                prefix += 1;
                if prefix >= 16 {
                    return None;
                }
            }
            let zero_count = (1usize << (prefix + 1)) - 1 + rom_pic_read(reader, prefix + 1)?;
            let mut taken = 0usize;
            while taken < zero_count && group_len < group_count {
                groups[group_len] = 0usize;
                group_len += 1;
                taken += 1;
            }
        }
        mode = 1 - mode;
    }

    let mut reordered = Vec::with_capacity(group_count);
    reordered.resize(group_count, 0usize);
    let mut reordered_index = 0usize;
    let mut y = 0usize;
    while y < width {
        let mut x = 0usize;
        while x < width * 8 {
            let mut group = 0usize;
            while group < 4 {
                let source = (y * 4 + group) * width * 8 + x;
                reordered[reordered_index] = groups[source];
                reordered_index += 1;
                group += 1;
            }
            x += 1;
        }
        y += 1;
    }
    let mut packed = Vec::with_capacity(width * width * 8);
    packed.resize(width * width * 8, 0usize);
    let mut index = 0usize;
    while index < packed.len() {
        let start = index * 4;
        packed[index] = reordered[start] * 0x40
            + reordered[start + 1] * 0x10
            + reordered[start + 2] * 4
            + reordered[start + 3];
        index += 1;
    }
    Some(packed)
}

const PIC_CODES: [[usize; 16]; 2] = [
    [0x0, 0x1, 0x3, 0x2, 0x7, 0x6, 0x4, 0x5, 0xf, 0xe, 0xc, 0xd, 0x8, 0x9, 0xb, 0xa],
    [0xf, 0xe, 0xc, 0xd, 0x8, 0x9, 0xb, 0xa, 0x0, 0x1, 0x3, 0x2, 0x7, 0x6, 0x4, 0x5],
];

fn rom_unfilter_pic_plane(plane: &mut [usize], width: usize) {
    let mut x = 0usize;
    while x < width * 8 {
        let mut filter_bit = 0usize;
        let mut y = 0usize;
        while y < width {
            let index = y * width * 8 + x;
            let high = PIC_CODES[filter_bit][plane[index] / 16];
            filter_bit = high % 2;
            let low = PIC_CODES[filter_bit][plane[index] % 16];
            filter_bit = low % 2;
            plane[index] = high * 16 + low;
            y += 1;
        }
        x += 1;
    }
}

fn rom_transpose_pic_tiles(data: &mut [u8], width: usize) {
    let tile_count = width * width;
    let mut index = 0usize;
    while index < tile_count {
        let other = (index * width + index / width) % tile_count;
        if index < other {
            let mut offset = 0usize;
            while offset < 16 {
                let left = index * 16 + offset;
                let right = other * 16 + offset;
                let held = data[left];
                data[left] = data[right];
                data[right] = held;
                offset += 1;
            }
        }
        index += 1;
    }
}

pub fn rom_decompress_pic(data: &[u8]) -> Option<(Vec<u8>, usize)> {
    let mut reader = PicBitReader {
        data,
        byte: 0,
        bit: 7,
    };
    let width = rom_pic_read(&mut reader, 4)?;
    let height = rom_pic_read(&mut reader, 4)?;
    if width == 0 || width != height {
        return None;
    }
    let order = rom_pic_read(&mut reader, 1)?;
    let mut filled_first = rom_fill_pic_plane(&mut reader, width)?;
    let mode_raw = rom_pic_read(&mut reader, 1)?;
    let mode = if mode_raw != 0 {
        mode_raw + rom_pic_read(&mut reader, 1)?
    } else {
        0usize
    };
    let mut filled_second = rom_fill_pic_plane(&mut reader, width)?;

    rom_unfilter_pic_plane(&mut filled_first, width);
    if mode != 1 {
        rom_unfilter_pic_plane(&mut filled_second, width);
    }
    if mode != 0 {
        let mut index = 0usize;
        while index < filled_second.len() {
            filled_second[index] ^= filled_first[index];
            index += 1;
        }
    }

    let (plane_a, plane_b) = if order == 0 {
        (filled_first, filled_second)
    } else {
        (filled_second, filled_first)
    };
    let mut output = Vec::with_capacity(plane_a.len() * 2);
    output.resize(plane_a.len() * 2, 0u8);
    let mut index = 0usize;
    while index < plane_a.len() {
        output[index * 2] = plane_a[index] as u8;
        output[index * 2 + 1] = plane_b[index] as u8;
        index += 1;
    }
    rom_transpose_pic_tiles(&mut output, width);
    Some((output, width))
}

pub fn rom_bcd(raw: &[u8]) -> usize {
    let mut value = 0usize;
    let mut index = 0usize;
    while index < raw.len() {
        value = value * 100 + (raw[index] / 16) as usize * 10 + (raw[index] % 16) as usize;
        index += 1;
    }
    value
}

pub fn hash_matches(rom_data: &[u8]) -> bool {
    let checksum = crate::sha1::digest(rom_data);
    let mut index = 0usize;
    while index < 20 {
        if checksum[index] != YELLOW_SHA1[index] {
            return false;
        }
        index += 1;
    }
    true
}
