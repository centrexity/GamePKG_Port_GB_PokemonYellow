// ROM-derived cache writer. All generated files live under the private save
// grant, prefixed exactly like GameVersion.cachePrefix in gen1recomp.

use crate::gamepkg;

pub const PREFIX: &str = "yellow/";

fn cache_push_byte(out: &mut String, byte: u8) {
    let mut buffer = [0u8; 4];
    out.push_str((byte as char).encode_utf8(&mut buffer));
}

fn cache_prefixed(relative: &str) -> String {
    let mut out = String::new();
    out.push_str(PREFIX);
    out.push_str(relative);
    out
}

fn cache_unsafe_path(relative: &str) -> bool {
    let bytes = relative.as_bytes();
    let mut index = 0usize;
    while index + 1 < bytes.len() {
        if bytes[index] == b'.' && bytes[index + 1] == b'.' {
            return true;
        }
        index += 1;
    }
    false
}

fn cache_parents(grant: u64, relative: &str) {
    let bytes = relative.as_bytes();
    let mut cursor = 0usize;
    while cursor < bytes.len() {
        if bytes[cursor] == b'/' && cursor > 0 {
            let mut directory = String::new();
            let mut index = 0usize;
            while index < cursor {
                cache_push_byte(&mut directory, bytes[index]);
                index += 1;
            }
            let _ = gamepkg::save_directory(grant, directory.as_str(), true);
        }
        cursor += 1;
    }
}

pub fn cache_exists(grant: u64, relative: &str) -> bool {
    if grant == 0 || cache_unsafe_path(relative) {
        return false;
    }
    let name = cache_prefixed(relative);
    let handle = match gamepkg::file_open_existing(grant, name.as_str()) {
        Ok(found) => found,
        Err(_) => return false,
    };
    let mut probe = [0u8; 1];
    let got = match gamepkg::file_read(handle, 0, &mut probe) {
        Ok(value) => value,
        Err(_) => 0,
    };
    let _ = gamepkg::file_close(handle);
    got > 0
}

pub fn cache_write(grant: u64, relative: &str, bytes: &[u8]) -> bool {
    if grant == 0 || cache_unsafe_path(relative) {
        return false;
    }
    let name = cache_prefixed(relative);
    cache_parents(grant, name.as_str());
    let handle = match gamepkg::file_open(grant, true, name.as_str()) {
        Ok(found) => found,
        Err(_) => return false,
    };
    let mut offset = 0usize;
    let mut ok = true;
    while offset < bytes.len() {
        let remaining = bytes.len() - offset;
        let take = if remaining > 32768 { 32768usize } else { remaining };
        if gamepkg::file_write(handle, offset as u64, &bytes[offset..offset + take]).is_err() {
            ok = false;
            break;
        }
        offset += take;
    }
    let closed = gamepkg::file_close(handle).is_ok();
    ok && closed
}
