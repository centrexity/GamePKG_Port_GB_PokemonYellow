// Minimal dependency-free JSON scanning helpers for the embedded ROM manifest.
// All positions are byte offsets into a valid UTF-8 manifest; no str slicing or
// UTF-8 conversion helpers are used.

fn jq_push_char(out: &mut String, character: char) {
    let mut buffer = [0u8; 4];
    out.push_str(character.encode_utf8(&mut buffer));
}

pub fn jq_write_utf8(out: &mut String, bytes: &[u8]) {
    let mut pos = 0usize;
    while pos < bytes.len() {
        let byte = bytes[pos];
        if byte < 0x80 {
            jq_push_char(out, byte as char);
            pos += 1;
            continue;
        }
        let width = if byte >= 0xf0 {
            4usize
        } else if byte >= 0xe0 {
            3usize
        } else if byte >= 0xc0 {
            2usize
        } else {
            1usize
        };
        if pos + width > bytes.len() {
            break;
        }
        jq_push_utf8(out, bytes, pos, width);
        pos += width;
    }
}

fn jq_push_utf8(out: &mut String, bytes: &[u8], pos: usize, width: usize) {
    let code = if width == 2 {
        ((bytes[pos] & 0x1f) as u32) << 6 | (bytes[pos + 1] & 0x3f) as u32
    } else if width == 3 {
        ((bytes[pos] & 0x0f) as u32) << 12
            | ((bytes[pos + 1] & 0x3f) as u32) << 6
            | (bytes[pos + 2] & 0x3f) as u32
    } else {
        ((bytes[pos] & 0x07) as u32) << 18
            | ((bytes[pos + 1] & 0x3f) as u32) << 12
            | ((bytes[pos + 2] & 0x3f) as u32) << 6
            | (bytes[pos + 3] & 0x3f) as u32
    };
    let character = match char::from_u32(code) {
        Some(found) => found,
        None => '\u{fffd}',
    };
    jq_push_char(out, character);
}

pub fn jq_space_end(bytes: &[u8], mut pos: usize) -> usize {
    while pos < bytes.len() {
        let byte = bytes[pos];
        if byte == b' ' || byte == b'\n' || byte == b'\r' || byte == b'\t' {
            pos += 1;
        } else {
            break;
        }
    }
    pos
}

fn jq_skip_string(bytes: &[u8], pos: usize) -> usize {
    let mut cursor = pos + 1;
    while cursor < bytes.len() {
        let byte = bytes[cursor];
        if byte == b'"' {
            return cursor + 1;
        }
        if byte == b'\\' {
            if cursor + 1 < bytes.len() && bytes[cursor + 1] == b'u' {
                cursor += 6;
            } else {
                cursor += 2;
            }
            continue;
        }
        cursor += 1;
    }
    cursor
}

pub fn jq_decode_string(bytes: &[u8]) -> (String, usize) {
    let mut out = String::new();
    if bytes.is_empty() || bytes[0] != b'"' {
        return (out, 0);
    }
    let mut pos = 1usize;
    while pos < bytes.len() {
        let byte = bytes[pos];
        if byte == b'"' {
            pos += 1;
            break;
        }
        if byte == b'\\' {
            pos += 1;
            if pos >= bytes.len() {
                break;
            }
            let escape = bytes[pos];
            pos += 1;
            if escape == b'u' {
                if pos + 4 > bytes.len() {
                    break;
                }
                let mut high = 0u32;
                let mut index = 0usize;
                while index < 4 {
                    let digit_byte = bytes[pos + index];
                    let digit = if digit_byte >= b'0' && digit_byte <= b'9' {
                        (digit_byte - b'0') as u32
                    } else if digit_byte >= b'a' && digit_byte <= b'f' {
                        (digit_byte - b'a' + 10) as u32
                    } else if digit_byte >= b'A' && digit_byte <= b'F' {
                        (digit_byte - b'A' + 10) as u32
                    } else {
                        0u32
                    };
                    high = high * 16 + digit;
                    index += 1;
                }
                pos += 4;
                let code = if high >= 0xd800
                    && high <= 0xdbff
                    && pos + 6 <= bytes.len()
                    && bytes[pos] == b'\\'
                    && bytes[pos + 1] == b'u'
                {
                    let mut low = 0u32;
                    let mut low_index = 0usize;
                    while low_index < 4 {
                        let digit_byte = bytes[pos + 2 + low_index];
                        let digit = if digit_byte >= b'0' && digit_byte <= b'9' {
                            (digit_byte - b'0') as u32
                        } else if digit_byte >= b'a' && digit_byte <= b'f' {
                            (digit_byte - b'a' + 10) as u32
                        } else if digit_byte >= b'A' && digit_byte <= b'F' {
                            (digit_byte - b'A' + 10) as u32
                        } else {
                            0u32
                        };
                        low = low * 16 + digit;
                        low_index += 1;
                    }
                    pos += 6;
                    0x10000 + ((high - 0xd800) << 10) + (low - 0xdc00)
                } else {
                    high
                };
                let character = match char::from_u32(code) {
                    Some(found) => found,
                    None => '\u{fffd}',
                };
                jq_push_char(&mut out, character);
                continue;
            }
            let escaped = match escape {
                b'"' => '"',
                b'\\' => '\\',
                b'/' => '/',
                b'b' => '\u{0008}',
                b'f' => '\u{000c}',
                b'n' => '\n',
                b'r' => '\r',
                b't' => '\t',
                _ => '\u{fffd}',
            };
            jq_push_char(&mut out, escaped);
            continue;
        }
        if byte < 0x80 {
            jq_push_char(&mut out, byte as char);
            pos += 1;
            continue;
        }
        let width = if byte >= 0xf0 {
            4usize
        } else if byte >= 0xe0 {
            3usize
        } else if byte >= 0xc0 {
            2usize
        } else {
            1usize
        };
        if pos + width > bytes.len() {
            break;
        }
        jq_push_utf8(&mut out, bytes, pos, width);
        pos += width;
    }
    (out, pos)
}

pub fn jq_string_value(bytes: &[u8]) -> String {
    let found = jq_decode_string(bytes);
    found.0
}

pub fn jq_number(bytes: &[u8]) -> i64 {
    let mut pos = jq_space_end(bytes, 0);
    let mut negative = false;
    if pos < bytes.len() && bytes[pos] == b'-' {
        negative = true;
        pos += 1;
    }
    let mut value = 0i64;
    while pos < bytes.len() && bytes[pos] >= b'0' && bytes[pos] <= b'9' {
        value = value * 10 + (bytes[pos] - b'0') as i64;
        pos += 1;
    }
    if negative {
        -value
    } else {
        value
    }
}

pub fn jq_array_count(bytes: &[u8]) -> usize {
    let mut pos = jq_space_end(bytes, 0);
    if pos >= bytes.len() || bytes[pos] != b'[' {
        return 0;
    }
    pos += 1;
    let mut count = 0usize;
    loop {
        pos = jq_space_end(bytes, pos);
        if pos >= bytes.len() || bytes[pos] == b']' {
            return count;
        }
        let end = jq_skip_value(bytes, pos);
        count += 1;
        pos = jq_space_end(bytes, end);
        if pos < bytes.len() && bytes[pos] == b',' {
            pos += 1;
            continue;
        }
        return count;
    }
}

pub fn jq_object_keys(bytes: &[u8]) -> Vec<String> {
    let mut pos = jq_space_end(bytes, 0);
    let mut keys = Vec::new();
    if pos >= bytes.len() || bytes[pos] != b'{' {
        return keys;
    }
    pos += 1;
    loop {
        pos = jq_space_end(bytes, pos);
        if pos >= bytes.len() || bytes[pos] == b'}' {
            break;
        }
        let (key, used) = jq_decode_string(&bytes[pos..]);
        pos += used;
        let key_index = keys.len();
        keys.resize(key_index + 1, String::new());
        keys[key_index] = key;
        pos = jq_space_end(bytes, pos);
        if pos >= bytes.len() || bytes[pos] != b':' {
            break;
        }
        pos += 1;
        pos = jq_skip_value(bytes, jq_space_end(bytes, pos));
        pos = jq_space_end(bytes, pos);
        if pos < bytes.len() && bytes[pos] == b',' {
            pos += 1;
            continue;
        }
        break;
    }
    let mut pass = 0usize;
    while pass < keys.len() {
        let mut at = 0usize;
        while at + 1 < keys.len() {
            if keys[at] > keys[at + 1] {
                keys.swap(at, at + 1);
            }
            at += 1;
        }
        pass += 1;
    }
    keys
}

pub fn jq_array_item(bytes: &[u8], wanted: usize) -> Option<(usize, usize)> {
    let mut pos = jq_space_end(bytes, 0);
    if pos >= bytes.len() || bytes[pos] != b'[' {
        return None;
    }
    pos += 1;
    let mut index = 0usize;
    loop {
        pos = jq_space_end(bytes, pos);
        if pos >= bytes.len() || bytes[pos] == b']' {
            return None;
        }
        let end = jq_skip_value(bytes, pos);
        if index == wanted {
            return Some((pos, end));
        }
        index += 1;
        pos = jq_space_end(bytes, end);
        if pos < bytes.len() && bytes[pos] == b',' {
            pos += 1;
            continue;
        }
        return None;
    }
}

pub fn jq_skip_value(bytes: &[u8], pos: usize) -> usize {
    let mut cursor = jq_space_end(bytes, pos);
    if cursor >= bytes.len() {
        return cursor;
    }
    let byte = bytes[cursor];
    if byte == b'"' {
        return jq_skip_string(bytes, cursor);
    }
    if byte == b'{' || byte == b'[' {
        let mut depth = 0usize;
        while cursor < bytes.len() {
            let current = bytes[cursor];
            if current == b'"' {
                cursor = jq_skip_string(bytes, cursor);
                continue;
            }
            if current == b'{' || current == b'[' {
                depth += 1;
            } else if current == b'}' || current == b']' {
                depth -= 1;
                if depth == 0 {
                    return cursor + 1;
                }
            }
            cursor += 1;
        }
        return cursor;
    }
    if byte == b't' {
        return cursor + 4;
    }
    if byte == b'f' {
        return cursor + 5;
    }
    if byte == b'n' {
        return cursor + 4;
    }
    while cursor < bytes.len() {
        let current = bytes[cursor];
        if (current >= b'0' && current <= b'9')
            || current == b'-'
            || current == b'+'
            || current == b'.'
            || current == b'e'
            || current == b'E'
        {
            cursor += 1;
        } else {
            break;
        }
    }
    cursor
}

pub fn jq_member_range(bytes: &[u8], wanted: &str) -> Option<(usize, usize)> {
    let mut pos = jq_space_end(bytes, 0);
    if pos >= bytes.len() || bytes[pos] != b'{' {
        return None;
    }
    pos += 1;
    loop {
        pos = jq_space_end(bytes, pos);
        if pos >= bytes.len() || bytes[pos] == b'}' {
            return None;
        }
        let (key, used) = jq_decode_string(&bytes[pos..]);
        pos += used;
        pos = jq_space_end(bytes, pos);
        if pos >= bytes.len() || bytes[pos] != b':' {
            return None;
        }
        pos += 1;
        let value_start = jq_space_end(bytes, pos);
        let value_end = jq_skip_value(bytes, value_start);
        if key == wanted {
            return Some((value_start, value_end));
        }
        pos = jq_space_end(bytes, value_end);
        if pos < bytes.len() && bytes[pos] == b',' {
            pos += 1;
            continue;
        }
        return None;
    }
}
