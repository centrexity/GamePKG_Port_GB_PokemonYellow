use crate::gamepkg;

// Thin wrappers over the audited native-services client. Game code never sees
// a host path, process handle or raw operating-system API.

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
    let mut save = 0u64;
    let mut index = 0usize;
    while index < list.len() {
        let grant = list[index];
        if grant.kind == 3 && rom_grant == 0 {
            rom_grant = grant.id;
        }
        if grant.kind == 2 && save == 0 {
            save = grant.id;
        }
        index += 1;
    }
    Grants { rom: rom_grant, save }
}

pub fn read_rom(grant: u64, target: &mut Vec<u8>) -> bool {
    if grant == 0 {
        return false;
    }
    let size = match gamepkg::file_size(grant) {
        Ok(value) => value,
        Err(_) => return false,
    };
    if size == 0 || size > 16 * 1024 * 1024 {
        return false;
    }
    let view = match gamepkg::file_rom_view(grant, 0, size) {
        Ok(value) => value,
        Err(_) => return false,
    };
    target.resize(size as usize, 0);
    let mut offset = 0u64;
    let mut ok = true;
    while offset < size {
        let remaining = size - offset;
        let want = if remaining > 32768 { 32768u64 } else { remaining };
        let mut chunk = [0u8; 32768];
        let got = match gamepkg::file_read(view, offset, &mut chunk[0..want as usize]) {
            Ok(value) => value,
            Err(_) => {
                ok = false;
                break;
            }
        };
        if got == 0 || got as u64 > want {
            ok = false;
            break;
        }
        let mut at = 0usize;
        while at < got {
            target[offset as usize + at] = chunk[at];
            at += 1;
        }
        offset += got as u64;
    }
    let _ = gamepkg::file_close(view);
    ok
}

pub fn load_settings(grant: u64) -> u8 {
    if grant == 0 {
        return 0;
    }
    let handle = match gamepkg::file_open_existing(grant, "settings.bin") {
        Ok(value) => value,
        Err(_) => return 0,
    };
    let mut blob = [0u8; 8];
    let got = match gamepkg::file_read(handle, 0, &mut blob) {
        Ok(value) => value,
        Err(_) => 0,
    };
    let _ = gamepkg::file_close(handle);
    if got > 0 {
        blob[0]
    } else {
        0
    }
}

pub fn save_settings(grant: u64, value: u8) -> bool {
    if grant == 0 {
        return false;
    }
    let handle = match gamepkg::file_open(grant, true, "settings.bin") {
        Ok(opened) => opened,
        Err(_) => return false,
    };
    let blob = [value, 0, 0, 0, 0, 0, 0, 0];
    let wrote = gamepkg::file_write(handle, 0, &blob);
    let closed = gamepkg::file_close(handle);
    if wrote.is_ok() && closed.is_ok() {
        true
    } else {
        false
    }
}

pub fn toggle_fullscreen() {
    let state = match gamepkg::window_state() {
        Ok(value) => value,
        Err(_) => return,
    };
    let _ = gamepkg::fullscreen(!state.fullscreen);
}

pub fn launch_scale() -> u8 {
    let settings = match gamepkg::launch_settings() {
        Ok(value) => value,
        Err(_) => return 0,
    };
    match settings.render_scale {
        Some(value) => value,
        None => 0,
    }
}

pub fn clock_now() -> (u64, u64) {
    match gamepkg::monotonic() {
        Ok(value) => value,
        Err(_) => (0, 0),
    }
}

pub fn wait_next(deadline: u64, generation: u64) -> Option<(u64, u64)> {
    match gamepkg::wait_until(deadline, generation) {
        Ok(value) => Some((value.0, value.1)),
        Err(_) => None,
    }
}

pub fn viewport() -> (u32, u32) {
    match gamepkg::window_state() {
        Ok(value) => (value.width, value.height),
        Err(_) => (0, 0),
    }
}

pub fn window_closed() -> bool {
    match gamepkg::window_state() {
        Ok(value) => value.closed,
        Err(_) => false,
    }
}
