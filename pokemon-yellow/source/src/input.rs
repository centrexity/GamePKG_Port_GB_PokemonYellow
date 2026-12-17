// Keyboard (USB HID) and Gamepad 0 input abstraction for GamePKG 0.4.x.
//
// Hotkeys:
//   ` (backtick, HID 0x35) -> toggle stats overlay
//   Alt + Enter            -> toggle fullscreen (Start suppressed while Alt held)
//   Alt + F4               -> clean immediate exit
//
// Game Boy Controls:
//   D-Pad  : Arrow keys / WASD / Gamepad D-Pad & Left Stick
//   A      : Z / C / J / Gamepad A (bit 12)
//   B      : X / V / K / Space / Gamepad B (bit 13)
//   Start  : Enter (without Alt) / Gamepad Start (bit 4)
//   Select : Backspace / Right Shift / Tab / Gamepad Select (bit 5)

use crate::gamepkg;
use crate::gb;

pub const HID_A: u32 = 0x04;
pub const HID_C: u32 = 0x06;
pub const HID_D: u32 = 0x07;
pub const HID_J: u32 = 0x0D;
pub const HID_K: u32 = 0x0E;
pub const HID_S: u32 = 0x16;
pub const HID_V: u32 = 0x19;
pub const HID_W: u32 = 0x1A;
pub const HID_X: u32 = 0x1B;
pub const HID_Z: u32 = 0x1D;

pub const HID_ENTER: u32 = 0x28;
pub const HID_BACKSPACE: u32 = 0x2A;
pub const HID_TAB: u32 = 0x2B;
pub const HID_SPACE: u32 = 0x2C;
pub const HID_BACKQUOTE: u32 = 0x35;
pub const HID_F4: u32 = 0x3D;

pub const HID_RIGHT: u32 = 0x4F;
pub const HID_LEFT: u32 = 0x50;
pub const HID_DOWN: u32 = 0x51;
pub const HID_UP: u32 = 0x52;
pub const HID_KP_ENTER: u32 = 0x58;

pub const HID_LEFT_ALT: u32 = 0xE2;
pub const HID_RIGHT_SHIFT: u32 = 0xE5;
pub const HID_RIGHT_ALT: u32 = 0xE6;

pub const STICK_DEAD_ZONE: i16 = 10500;

pub struct InputState {
    pub keys: [bool; 512],
    pub left_alt: bool,
    pub right_alt: bool,
}

pub struct InputSample {
    pub held: u8,
    pub toggle_stats: bool,
    pub toggle_fullscreen: bool,
    pub quit_now: bool,
}

impl InputState {
    pub const fn new() -> InputState {
        InputState {
            keys: [false; 512],
            left_alt: false,
            right_alt: false,
        }
    }

    pub fn alt_held(&self) -> bool {
        self.left_alt || self.right_alt
    }

    pub fn clear_all(&mut self) {
        let mut i = 0usize;
        while i < 512 {
            self.keys[i] = false;
            i += 1;
        }
        self.left_alt = false;
        self.right_alt = false;
    }

    pub fn sample(&mut self) -> InputSample {
        let mut want_stats = false;
        let mut want_fullscreen = false;
        let mut want_quit = false;

        if let Ok(events) = gamepkg::input_events() {
            let mut idx = 0usize;
            while idx < events.len() {
                let ev = events[idx];
                if ev.kind == 0 {
                    self.clear_all();
                } else if ev.kind == 1 || ev.kind == 2 {
                    let down = ev.kind == 1;
                    if ev.code == HID_LEFT_ALT {
                        self.left_alt = down;
                    } else if ev.code == HID_RIGHT_ALT {
                        self.right_alt = down;
                    }
                    if down {
                        if ev.code == HID_BACKQUOTE {
                            want_stats = true;
                        } else if ev.code == HID_F4 && self.alt_held() {
                            want_quit = true;
                        } else if (ev.code == HID_ENTER || ev.code == HID_KP_ENTER)
                            && self.alt_held()
                        {
                            want_fullscreen = true;
                        } else if (ev.code as usize) < 512 {
                            self.keys[ev.code as usize] = true;
                        }
                    } else if (ev.code as usize) < 512 {
                        self.keys[ev.code as usize] = false;
                    }
                }
                idx += 1;
            }
        }

        let mut held = self.keyboard_gb_mask();

        if let Ok(pad) = gamepkg::gamepad(0) {
            if pad.device != 0 {
                held |= gamepad_gb_mask(&pad);
            }
        }

        InputSample {
            held,
            toggle_stats: want_stats,
            toggle_fullscreen: want_fullscreen,
            quit_now: want_quit,
        }
    }

    pub fn keyboard_gb_mask(&self) -> u8 {
        let mut mask = 0u8;
        if self.keys[HID_LEFT as usize] || self.keys[HID_A as usize] {
            mask |= gb::BTN_LEFT;
        }
        if self.keys[HID_RIGHT as usize] || self.keys[HID_D as usize] {
            mask |= gb::BTN_RIGHT;
        }
        if self.keys[HID_UP as usize] || self.keys[HID_W as usize] {
            mask |= gb::BTN_UP;
        }
        if self.keys[HID_DOWN as usize] || self.keys[HID_S as usize] {
            mask |= gb::BTN_DOWN;
        }
        if self.keys[HID_Z as usize]
            || self.keys[HID_C as usize]
            || self.keys[HID_J as usize]
        {
            mask |= gb::BTN_A;
        }
        if self.keys[HID_X as usize]
            || self.keys[HID_V as usize]
            || self.keys[HID_K as usize]
            || self.keys[HID_SPACE as usize]
        {
            mask |= gb::BTN_B;
        }
        if !self.alt_held()
            && (self.keys[HID_ENTER as usize] || self.keys[HID_KP_ENTER as usize])
        {
            mask |= gb::BTN_START;
        }
        if self.keys[HID_BACKSPACE as usize]
            || self.keys[HID_RIGHT_SHIFT as usize]
            || self.keys[HID_TAB as usize]
        {
            mask |= gb::BTN_SELECT;
        }
        mask
    }
}

// GamePKG 0.4.x raw gamepad button layout (op 41):
//   bit 0: D-pad Up, bit 1: Down, bit 2: Left, bit 3: Right
//   bit 4: START, bit 5: SELECT
//   bit 12: A, bit 13: B, bit 14: Y, bit 15: X
pub fn gamepad_gb_mask(pad: &gamepkg::Gamepad) -> u8 {
    let mut mask = 0u8;
    let b = pad.buttons;
    if (b & 1) != 0 || pad.left_y > STICK_DEAD_ZONE {
        mask |= gb::BTN_UP;
    }
    if (b & 2) != 0 || pad.left_y < -STICK_DEAD_ZONE {
        mask |= gb::BTN_DOWN;
    }
    if (b & 4) != 0 || pad.left_x < -STICK_DEAD_ZONE {
        mask |= gb::BTN_LEFT;
    }
    if (b & 8) != 0 || pad.left_x > STICK_DEAD_ZONE {
        mask |= gb::BTN_RIGHT;
    }
    if (b & (1 << 12)) != 0 || (b & (1 << 15)) != 0 {
        mask |= gb::BTN_A;
    }
    if (b & (1 << 13)) != 0 || (b & (1 << 14)) != 0 {
        mask |= gb::BTN_B;
    }
    if (b & (1 << 4)) != 0 {
        mask |= gb::BTN_START;
    }
    if (b & (1 << 5)) != 0 {
        mask |= gb::BTN_SELECT;
    }
    mask
}
