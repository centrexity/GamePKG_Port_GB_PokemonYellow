// Thin safe wrappers over GamePKG 0.4.x native services.
// Game code never sees host paths, process handles, or raw OS APIs.

use crate::gamepkg;

pub const GRANT_KIND_SAVE: u32 = 2;
pub const GRANT_KIND_ROM: u32 = 3;

pub struct Grants {
    pub rom: u64,
    pub save: u64,
}

pub fn collect_grants() -> Grants {
    let list = match gamepkg::grants() {
        Ok(value) => value,
        Err(_) => return Grants { rom: 0, save: 0 },
    };
    let mut rom_grant = 0u64;
    let mut save_grant = 0u64;
    let mut idx = 0usize;
    while idx < list.len() {
        let g = list[idx];
        if g.kind == GRANT_KIND_ROM && rom_grant == 0 {
            rom_grant = g.id;
        }
        if g.kind == GRANT_KIND_SAVE && save_grant == 0 {
            save_grant = g.id;
        }
        idx += 1;
    }
    Grants {
        rom: rom_grant,
        save: save_grant,
    }
}

pub fn read_rom(grant: u64) -> Option<Vec<u8>> {
    if grant == 0 {
        return None;
    }
    let size = match gamepkg::file_size(grant) {
        Ok(v) => v,
        Err(_) => return None,
    };
    if size == 0 || size > 16 * 1024 * 1024 {
        return None;
    }
    let view = match gamepkg::file_rom_view(grant, 0, size) {
        Ok(v) => v,
        Err(_) => return None,
    };
    let mut out = Vec::with_capacity(size as usize);
    out.resize(size as usize, 0u8);
    let mut offset = 0u64;
    while offset < size {
        let rem = size - offset;
        let want = if rem > 65536 { 65536u64 } else { rem };
        let start = offset as usize;
        let end = start + (want as usize);
        let got = match gamepkg::file_read(view, offset, &mut out[start..end]) {
            Ok(n) => n,
            Err(_) => {
                let _ = gamepkg::file_close(view);
                return None;
            }
        };
        if got == 0 || (got as u64) > want {
            let _ = gamepkg::file_close(view);
            return None;
        }
        offset += got as u64;
    }
    let _ = gamepkg::file_close(view);
    Some(out)
}

pub fn load_sram(grant: u64, dst: &mut [u8]) -> bool {
    if grant == 0 {
        return false;
    }
    let handle = match gamepkg::file_open_existing(grant, "sram.sav") {
        Ok(h) => h,
        Err(_) => return false,
    };
    let mut offset = 0usize;
    let mut ok = true;
    while offset < dst.len() {
        let rem = dst.len() - offset;
        let want = if rem > 8192 { 8192 } else { rem };
        match gamepkg::file_read(handle, offset as u64, &mut dst[offset..offset + want]) {
            Ok(0) => break,
            Ok(got) => offset += got,
            Err(_) => {
                ok = false;
                break;
            }
        }
    }
    let _ = gamepkg::file_close(handle);
    ok && offset > 0
}

pub fn save_sram(grant: u64, data: &[u8]) -> bool {
    if grant == 0 || data.is_empty() {
        return false;
    }
    // Atomic write via temp file + durable replace
    let tmp = match gamepkg::file_open(grant, true, "sram.tmp") {
        Ok(h) => h,
        Err(_) => return false,
    };
    let mut offset = 0usize;
    let mut ok = true;
    while offset < data.len() {
        let rem = data.len() - offset;
        let chunk = if rem > 8192 { 8192 } else { rem };
        if gamepkg::file_write(tmp, offset as u64, &data[offset..offset + chunk]).is_err() {
            ok = false;
            break;
        }
        offset += chunk;
    }
    let _ = gamepkg::file_sync(tmp);
    let closed = gamepkg::file_close(tmp).is_ok();
    if !ok || !closed {
        return false;
    }
    match gamepkg::file_replace(grant, "sram.tmp", "sram.sav", true) {
        Ok(()) => true,
        Err(-6) => true, // Published, directory sync unproven
        Err(_) => {
            // Fallback direct write
            let direct = match gamepkg::file_open(grant, true, "sram.sav") {
                Ok(h) => h,
                Err(_) => return false,
            };
            let w_ok = gamepkg::file_write(direct, 0, data).is_ok();
            let _ = gamepkg::file_close(direct);
            w_ok
        }
    }
}

pub fn load_settings(grant: u64) -> u8 {
    if grant == 0 {
        return 0;
    }
    let handle = match gamepkg::file_open_existing(grant, "settings.bin") {
        Ok(h) => h,
        Err(_) => return 0,
    };
    let mut blob = [0u8; 8];
    let got = match gamepkg::file_read(handle, 0, &mut blob) {
        Ok(n) => n,
        Err(_) => 0,
    };
    let _ = gamepkg::file_close(handle);
    if got > 0 {
        blob[0]
    } else {
        0
    }
}

pub fn save_settings(grant: u64, stats_flag: u8) -> bool {
    if grant == 0 {
        return false;
    }
    let handle = match gamepkg::file_open(grant, true, "settings.bin") {
        Ok(h) => h,
        Err(_) => return false,
    };
    let blob = [stats_flag, 0, 0, 0, 0, 0, 0, 0];
    let w_ok = gamepkg::file_write(handle, 0, &blob).is_ok();
    let c_ok = gamepkg::file_close(handle).is_ok();
    w_ok && c_ok
}

pub fn toggle_fullscreen() {
    if let Ok(ws) = gamepkg::window_state() {
        let _ = gamepkg::fullscreen(!ws.fullscreen);
    }
}

pub fn submit_stereo_audio(pcm: &[i16]) {
    if pcm.len() < 2 {
        return;
    }
    // Chunk to <= 1600 stereo frames (3200 i16 samples) per call
    let mut off = 0usize;
    while off + 2 <= pcm.len() {
        let rem = pcm.len() - off;
        let take = if rem > 3200 { 3200 } else { rem & !1usize };
        if take >= 2 {
            let _ = gamepkg::audio(&pcm[off..off + take], 2);
        }
        off += take;
    }
}
