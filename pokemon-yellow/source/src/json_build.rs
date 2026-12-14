// Small JSON fragment builder used to construct generated Lua tables. The
// fragments are fed through the same LuaWriter-equivalent serializer as the
// manifest's verbatim sections, keeping generated table formatting identical.

use crate::json;

fn jb_push(out: &mut String, byte: u8) {
    let mut buffer = [0u8; 4];
    out.push_str((byte as char).encode_utf8(&mut buffer));
}

pub fn jb_quote(value: &str, out: &mut String) {
    jb_push(out, b'"');
    let mut index = 0usize;
    while index < value.len() {
        let byte = value.as_bytes()[index];
        if byte == b'\\' {
            out.push_str("\\\\");
        } else if byte == b'"' {
            out.push_str("\\\"");
        } else if byte == b'\n' {
            out.push_str("\\n");
        } else if byte == b'\r' {
            out.push_str("\\r");
        } else if byte == b'\t' {
            out.push_str("\\t");
        } else if byte < 0x20 {
            out.push_str("\\u00");
            let high = byte >> 4;
            let low = byte & 0x0f;
            jb_push(out, if high < 10 { b'0' + high } else { b'a' + high - 10 });
            jb_push(out, if low < 10 { b'0' + low } else { b'a' + low - 10 });
        } else if byte < 0x80 {
            jb_push(out, byte);
        } else {
            let width = if byte >= 0xf0 {
                4usize
            } else if byte >= 0xe0 {
                3usize
            } else {
                2usize
            };
            if index + width > value.len() {
                break;
            }
            json::jq_write_utf8(out, &value.as_bytes()[index..index + width]);
            index += width;
            continue;
        }
        index += 1;
    }
    jb_push(out, b'"');
}

pub fn jb_string(value: &str) -> String {
    let mut out = String::new();
    jb_quote(value, &mut out);
    out
}

pub fn jb_number(value: usize) -> String {
    let mut out = String::new();
    if value == 0 {
        out.push('0');
        return out;
    }
    let mut digits = [0u8; 24];
    let mut count = 0usize;
    let mut remaining = value;
    while remaining > 0 {
        digits[count] = b'0' + (remaining % 10) as u8;
        remaining /= 10;
        count += 1;
    }
    while count > 0 {
        count -= 1;
        jb_push(&mut out, digits[count]);
    }
    out
}

pub fn jb_signed(value: i64) -> String {
    if value < 0 {
        let out = jb_number((-(value as i128)) as usize);
        let mut shifted = String::from("-");
        shifted.push_str(&out);
        return shifted;
    }
    jb_number(value as usize)
}

pub fn jb_boolean(value: bool) -> String {
    if value {
        String::from("true")
    } else {
        String::from("false")
    }
}

pub fn jb_array_begin() -> String {
    let mut out = String::new();
    out.push('[');
    out
}

pub fn jb_array_add(out: &mut String, value: &str) {
    if out.len() > 1 {
        out.push(',');
    }
    out.push_str(value);
}

pub fn jb_array_end(out: &mut String) {
    out.push(']');
}

pub fn jb_object_begin() -> String {
    let mut out = String::new();
    out.push('{');
    out
}

pub fn jb_object_add(out: &mut String, key: &str, value: &str) {
    if out.len() > 1 {
        out.push(',');
    }
    jb_quote(key, out);
    out.push(':');
    out.push_str(value);
}

pub fn jb_object_add_index(out: &mut String, index: usize, value: &str) {
    if out.len() > 1 {
        out.push(',');
    }
    let mut marker = String::from("#");
    marker.push_str(&jb_number(index));
    jb_quote(marker.as_str(), out);
    jb_push(out, b':');
    out.push_str(value);
}

pub fn jb_object_end(out: &mut String) {
    out.push('}');
}

pub fn jb_array_of_strings(values: &[String]) -> String {
    let mut out = jb_array_begin();
    let mut index = 0usize;
    while index < values.len() {
        jb_array_add(&mut out, &jb_string(values[index].as_str()));
        index += 1;
    }
    jb_array_end(&mut out);
    out
}

pub fn jb_array_of_numbers(values: &[usize]) -> String {
    let mut out = jb_array_begin();
    let mut index = 0usize;
    while index < values.len() {
        jb_array_add(&mut out, &jb_number(values[index]));
        index += 1;
    }
    jb_array_end(&mut out);
    out
}

pub fn jb_array_of_bytes(values: &[u8]) -> String {
    let mut out = jb_array_begin();
    let mut index = 0usize;
    while index < values.len() {
        jb_array_add(&mut out, &jb_number(values[index] as usize));
        index += 1;
    }
    jb_array_end(&mut out);
    out
}
