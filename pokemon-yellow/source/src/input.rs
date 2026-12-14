use crate::gamepkg;

// Game Boy button abstraction over native-service keyboard and controller
// events. Physical key codes are USB HID usages, not SDL scancodes.

pub const GB_A: u8 = 1;
pub const GB_B: u8 = 2;
pub const GB_SELECT: u8 = 4;
pub const GB_START: u8 = 8;
pub const GB_RIGHT: u8 = 16;
pub const GB_LEFT: u8 = 32;
pub const GB_UP: u8 = 64;
pub const GB_DOWN: u8 = 128;

pub const KEY_BACKQUOTE: u32 = 53;
pub const KEY_ALT_LEFT: u32 = 226;
pub const KEY_ALT_RIGHT: u32 = 230;
pub const KEY_ENTER: u32 = 40;
pub const KEY_F4: u32 = 61;

pub struct Pad {
    pub held: u8,
    pub toggle_stats: bool,
    pub toggle_fullscreen: bool,
    pub close_request: bool,
}

pub fn sample(keyboard: &mut [bool; 512]) -> Pad {
    let mut held = 0u8;
    let mut toggle_stats = false;
    let mut fullscreen_request = false;
    let mut close_request = false;
    let mut alt = false;

    let events = match gamepkg::input_events() {
        Ok(value) => value,
        Err(_) => Vec::new(),
    };
    let mut index = 0usize;
    while index < events.len() {
        let event = events[index];
        if event.kind == 0 {
            let mut slot = 0usize;
            while slot < 512 {
                keyboard[slot] = false;
                slot += 1;
            }
            held = 0;
            alt = false;
        }
        if event.kind == 1 || event.kind == 2 {
            if event.code < 512 {
                keyboard[event.code as usize] = event.kind == 1;
            }
            if event.kind == 1 {
                if event.code == KEY_BACKQUOTE {
                    toggle_stats = true;
                }
                if event.code == KEY_ALT_LEFT || event.code == KEY_ALT_RIGHT {
                    alt = true;
                }
                if alt && event.code == KEY_ENTER {
                    fullscreen_request = true;
                }
                if alt && event.code == KEY_F4 {
                    close_request = true;
                }
            } else if event.code == KEY_ALT_LEFT || event.code == KEY_ALT_RIGHT {
                alt = false;
            }
        }
        index += 1;
    }

    let mut code = 0usize;
    while code < 512 {
        if keyboard[code] {
            held |= map_key(code as u32);
        }
        code += 1;
    }

    match gamepkg::gamepad(0) {
        Ok(value) => {
            if value.device != 0 {
                held |= gamepad_bits(&value);
            }
        }
        Err(_) => {}
    }

    Pad {
        held: held,
        toggle_stats: toggle_stats,
        toggle_fullscreen: fullscreen_request,
        close_request: close_request,
    }
}

fn map_key(code: u32) -> u8 {
    let mut value = 0u8;
    if code == 80 || code == 4 {
        value |= GB_LEFT;
    }
    if code == 79 || code == 7 {
        value |= GB_RIGHT;
    }
    if code == 82 || code == 26 {
        value |= GB_UP;
    }
    if code == 81 || code == 22 {
        value |= GB_DOWN;
    }
    if code == 44 || code == 27 {
        value |= GB_B;
    }
    if code == 6 {
        value |= GB_A;
    }
    if code == 40 {
        value |= GB_START;
    }
    if code == 43 {
        value |= GB_SELECT;
    }
    value
}

fn bit(enabled: bool, mask: u8) -> u8 {
    if enabled {
        mask
    } else {
        0
    }
}

fn gamepad_bits(pad: &gamepkg::Gamepad) -> u8 {
    let mut value = 0u8;
    let buttons = pad.buttons;
    value |= bit(buttons & 4 != 0 || pad.left_x < -10500, GB_LEFT);
    value |= bit(buttons & 8 != 0 || pad.left_x > 10500, GB_RIGHT);
    value |= bit(buttons & 1 != 0 || pad.left_y > 10500, GB_UP);
    value |= bit(buttons & 2 != 0 || pad.left_y < -10500, GB_DOWN);
    value |= bit(buttons & 0x10 != 0, GB_B);
    value |= bit(buttons & 0x20 != 0 || buttons & 0x1000 != 0, GB_A);
    value |= bit(buttons & 0x40 != 0 || buttons & 0x2000 != 0, GB_START);
    value |= bit(buttons & 0x80 != 0 || buttons & 0x8000 != 0, GB_SELECT);
    value
}

pub fn pressed(current: u8, previous: u8) -> u8 {
    current & (!previous)
}
