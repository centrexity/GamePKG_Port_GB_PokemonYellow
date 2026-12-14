// Lua table serializer matching gen1recomp's LuaWriter.encode output.
// JSON values are streamed from raw byte slices so object keys can be sorted
// without materialising a generic JSON tree or using str conversion helpers.

use crate::json;

fn jw_push_char(out: &mut String, character: char) {
    let mut buffer = [0u8; 4];
    out.push_str(character.encode_utf8(&mut buffer));
}

pub fn jw_encode_json(bytes: &[u8]) -> String {
    let mut out = String::new();
    out.push_str("return ");
    jw_value(bytes, 0, &mut out);
    jw_push_char(&mut out, '\n');
    out
}

fn jw_padding(indent: usize, out: &mut String) {
    let mut level = 0usize;
    while level < indent {
        out.push_str("  ");
        level += 1;
    }
}

fn jw_quoted(value: &str, out: &mut String) {
    jw_push_char(out, '"');
    let mut index = 0usize;
    while index < value.len() {
        let byte = value.as_bytes()[index];
        if byte == b'\\' {
            out.push_str("\\\\");
            index += 1;
        } else if byte == b'"' {
            out.push_str("\\\"");
            index += 1;
        } else if byte == b'\n' {
            out.push_str("\\n");
            index += 1;
        } else if byte == b'\r' {
            out.push_str("\\r");
            index += 1;
        } else if byte == b'\t' {
            out.push_str("\\t");
            index += 1;
        } else if byte < 0x20 {
            jw_push_char(out, '\\');
            jw_push_char(out, (b'0' + (byte / 100)) as char);
            jw_push_char(out, (b'0' + ((byte / 10) % 10)) as char);
            jw_push_char(out, (b'0' + (byte % 10)) as char);
            index += 1;
        } else if byte < 0x80 {
            jw_push_char(out, byte as char);
            index += 1;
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
        }
    }
    jw_push_char(out, '"');
}

fn jw_keyword(value: &str) -> bool {
    match value {
        "and" | "break" | "do" | "else" | "elseif" | "end" | "false" | "for" | "function"
        | "goto" | "if" | "in" | "local" | "nil" | "not" | "or" | "repeat" | "return"
        | "then" | "true" | "until" | "while" => true,
        _ => false,
    }
}

fn jw_identifier(value: &str) -> bool {
    if value.is_empty() || jw_keyword(value) {
        return false;
    }
    let bytes = value.as_bytes();
    let first = bytes[0];
    if !((first >= b'a' && first <= b'z')
        || (first >= b'A' && first <= b'Z')
        || first == b'_')
    {
        return false;
    }
    let mut index = 1usize;
    while index < bytes.len() {
        let byte = bytes[index];
        if !((byte >= b'a' && byte <= b'z')
            || (byte >= b'A' && byte <= b'Z')
            || (byte >= b'0' && byte <= b'9')
            || byte == b'_')
        {
            return false;
        }
        index += 1;
    }
    true
}

fn jw_numeric_key(key: &str) -> bool {
    let bytes = key.as_bytes();
    if bytes.len() < 2 || bytes[0] != b'#' {
        return false;
    }
    let mut index = 1usize;
    while index < bytes.len() {
        if bytes[index] < b'0' || bytes[index] > b'9' {
            return false;
        }
        index += 1;
    }
    true
}

fn jw_key(key: &str, out: &mut String) {
    if jw_identifier(key) {
        out.push_str(key);
    } else if jw_numeric_key(key) {
        let bytes = key.as_bytes();
        jw_push_char(out, '[');
        let mut index = 1usize;
        while index < bytes.len() {
            jw_push_char(out, bytes[index] as char);
            index += 1;
        }
        jw_push_char(out, ']');
    } else {
        jw_push_char(out, '[');
        jw_quoted(key, out);
        jw_push_char(out, ']');
    }
}

fn jw_sort_pairs(pairs: &mut Vec<(String, usize, usize)>) {
    let mut pass = 0usize;
    while pass < pairs.len() {
        let mut at = 0usize;
        while at + 1 < pairs.len() {
            if pairs[at].0 > pairs[at + 1].0 {
                pairs.swap(at, at + 1);
            }
            at += 1;
        }
        pass += 1;
    }
}

fn jw_array(bytes: &[u8], mut pos: usize, indent: usize, out: &mut String) -> usize {
    pos += 1;
    let mut count = 0usize;
    let mut scan = pos;
    loop {
        scan = json::jq_space_end(bytes, scan);
        if scan >= bytes.len() || bytes[scan] == b']' {
            break;
        }
        let end = json::jq_skip_value(bytes, scan);
        count += 1;
        scan = json::jq_space_end(bytes, end);
        if scan < bytes.len() && bytes[scan] == b',' {
            scan += 1;
            continue;
        }
        break;
    }
    if count == 0 {
        out.push_str("{}");
        if scan < bytes.len() && bytes[scan] == b']' {
            return scan + 1;
        }
        return scan;
    }
    out.push_str("{\n");
    let mut cursor = pos;
    let mut index = 0usize;
    while index < count {
        cursor = json::jq_space_end(bytes, cursor);
        let end = json::jq_skip_value(bytes, cursor);
        jw_padding(indent + 1, out);
        jw_value(&bytes[cursor..end], indent + 1, out);
        out.push_str(",\n");
        cursor = json::jq_space_end(bytes, end);
        if cursor < bytes.len() && bytes[cursor] == b',' {
            cursor += 1;
        }
        index += 1;
    }
    jw_padding(indent, out);
    jw_push_char(out, '}');
    if cursor < bytes.len() && bytes[cursor] == b']' {
        return cursor + 1;
    }
    cursor
}

fn jw_object(bytes: &[u8], mut pos: usize, indent: usize, out: &mut String) -> usize {
    let object_start = pos;
    pos += 1;
    let mut count = 0usize;
    let mut scan = pos;
    loop {
        scan = json::jq_space_end(bytes, scan);
        if scan >= bytes.len() || bytes[scan] == b'}' {
            break;
        }
        let (_, key_used) = json::jq_decode_string(&bytes[scan..]);
        scan += key_used;
        scan = json::jq_space_end(bytes, scan);
        if scan >= bytes.len() || bytes[scan] != b':' {
            break;
        }
        scan += 1;
        let value_start = json::jq_space_end(bytes, scan);
        let value_end = json::jq_skip_value(bytes, value_start);
        count += 1;
        scan = json::jq_space_end(bytes, value_end);
        if scan < bytes.len() && bytes[scan] == b',' {
            scan += 1;
            continue;
        }
        break;
    }
    if count == 0 {
        out.push_str("{}");
        if scan < bytes.len() && bytes[scan] == b'}' {
            return scan + 1;
        }
        return scan;
    }
    let mut pairs: Vec<(String, usize, usize)> = Vec::new();
    pairs.resize(count, (String::new(), 0usize, 0usize));
    let mut cursor = object_start + 1;
    let mut index = 0usize;
    while index < count {
        cursor = json::jq_space_end(bytes, cursor);
        let (key, key_used) = json::jq_decode_string(&bytes[cursor..]);
        cursor += key_used;
        cursor = json::jq_space_end(bytes, cursor);
        if cursor < bytes.len() && bytes[cursor] == b':' {
            cursor += 1;
        }
        let value_start = json::jq_space_end(bytes, cursor);
        let value_end = json::jq_skip_value(bytes, value_start);
        pairs[index] = (key, value_start, value_end);
        cursor = json::jq_space_end(bytes, value_end);
        if cursor < bytes.len() && bytes[cursor] == b',' {
            cursor += 1;
        }
        index += 1;
    }
    jw_sort_pairs(&mut pairs);
    out.push_str("{\n");
    let mut at = 0usize;
    while at < pairs.len() {
        jw_padding(indent + 1, out);
        jw_key(pairs[at].0.as_str(), out);
        out.push_str(" = ");
        jw_value(&bytes[pairs[at].1..pairs[at].2], indent + 1, out);
        out.push_str(",\n");
        at += 1;
    }
    jw_padding(indent, out);
    jw_push_char(out, '}');
    if cursor < bytes.len() && bytes[cursor] == b'}' {
        return cursor + 1;
    }
    cursor
}

fn jw_value(bytes: &[u8], indent: usize, out: &mut String) {
    let pos = json::jq_space_end(bytes, 0);
    if pos >= bytes.len() {
        return;
    }
    let byte = bytes[pos];
    if byte == b'n' {
        out.push_str("nil");
        return;
    }
    if byte == b't' {
        out.push_str("true");
        return;
    }
    if byte == b'f' {
        out.push_str("false");
        return;
    }
    if byte == b'"' {
        let (decoded, _) = json::jq_decode_string(&bytes[pos..]);
        jw_quoted(decoded.as_str(), out);
        return;
    }
    if byte == b'[' {
        jw_array(bytes, pos, indent, out);
        return;
    }
    if byte == b'{' {
        jw_object(bytes, pos, indent, out);
        return;
    }
    let end = json::jq_skip_value(bytes, pos);
    let mut cursor = pos;
    while cursor < end {
        jw_push_char(out, bytes[cursor] as char);
        cursor += 1;
    }
}
