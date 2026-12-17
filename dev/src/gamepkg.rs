// Dev-only shim mirroring GamePKG 0.4.x's injected `mod gamepkg` API for
// headless unit tests and `yellow-dev` playthrough verification.
// Never packaged inside `pokemon-yellow/`.

#[derive(Clone, Copy, Debug)]
pub struct Grant {
    pub id: u64,
    pub kind: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct WindowState {
    pub width: u32,
    pub height: u32,
    pub fullscreen: bool,
    pub focused: bool,
    pub closed: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct InputEvent {
    pub kind: u32,
    pub code: u32,
    pub x: i16,
    pub y: i16,
}

#[derive(Clone, Copy, Debug)]
pub struct Gamepad {
    pub device: u64,
    pub buttons: u32,
    pub left_x: i16,
    pub left_y: i16,
    pub right_x: i16,
    pub right_y: i16,
    pub left_trigger: u16,
    pub right_trigger: u16,
}

#[derive(Clone, Copy, Debug)]
pub struct ImageDraw {
    pub image: u64,
    pub rect: [f32; 4],
    pub linear: bool,
    pub shader: Option<u64>,
}

#[derive(Clone, Copy, Debug)]
pub struct LaunchSettings {
    pub fullscreen: Option<bool>,
    pub widescreen: Option<bool>,
    pub render_scale: Option<u8>,
    pub antialiasing: Option<u8>,
    pub texture_lod: Option<u8>,
    pub sharpening_percent: Option<u8>,
    pub widescreen_hud: Option<bool>,
    pub menu_hud_scale: Option<u8>,
}

// SIMD compatibility helpers (scalar deterministic mirror of GamePKG client.rs)
pub fn simd_u32x4_xor(a: [u32; 4], b: [u32; 4]) -> [u32; 4] {
    [a[0] ^ b[0], a[1] ^ b[1], a[2] ^ b[2], a[3] ^ b[3]]
}
pub fn simd_u32x4_or(a: [u32; 4], b: [u32; 4]) -> [u32; 4] {
    [a[0] | b[0], a[1] | b[1], a[2] | b[2], a[3] | b[3]]
}
pub fn simd_u32x4_shl(v: [u32; 4], bits: u32) -> [u32; 4] {
    [
        v[0].wrapping_shl(bits),
        v[1].wrapping_shl(bits),
        v[2].wrapping_shl(bits),
        v[3].wrapping_shl(bits),
    ]
}
pub fn simd_u32x4_shr(v: [u32; 4], bits: u32) -> [u32; 4] {
    [
        v[0].wrapping_shr(bits),
        v[1].wrapping_shr(bits),
        v[2].wrapping_shr(bits),
        v[3].wrapping_shr(bits),
    ]
}
pub fn simd_u32x8_add(a: [u32; 8], b: [u32; 8]) -> [u32; 8] {
    [
        a[0].wrapping_add(b[0]),
        a[1].wrapping_add(b[1]),
        a[2].wrapping_add(b[2]),
        a[3].wrapping_add(b[3]),
        a[4].wrapping_add(b[4]),
        a[5].wrapping_add(b[5]),
        a[6].wrapping_add(b[6]),
        a[7].wrapping_add(b[7]),
    ]
}
pub fn simd_u32x8_or(a: [u32; 8], b: [u32; 8]) -> [u32; 8] {
    [
        a[0] | b[0],
        a[1] | b[1],
        a[2] | b[2],
        a[3] | b[3],
        a[4] | b[4],
        a[5] | b[5],
        a[6] | b[6],
        a[7] | b[7],
    ]
}
pub fn simd_f32x8_mul_add(a: [f32; 8], b: [f32; 8], c: [f32; 8]) -> [f32; 8] {
    [
        a[0] * b[0] + c[0],
        a[1] * b[1] + c[1],
        a[2] * b[2] + c[2],
        a[3] * b[3] + c[3],
        a[4] * b[4] + c[4],
        a[5] * b[5] + c[5],
        a[6] * b[6] + c[6],
        a[7] * b[7] + c[7],
    ]
}

// Stubbed host service calls for dev/unit tests
pub fn grants() -> Result<Vec<Grant>, i32> {
    Ok(Vec::new())
}
pub fn file_size(_handle: u64) -> Result<u64, i32> {
    Err(-1)
}
pub fn file_rom_view(_grant: u64, _start: u64, _len: u64) -> Result<u64, i32> {
    Err(-1)
}
pub fn file_read(_handle: u64, _offset: u64, _reply: &mut [u8]) -> Result<usize, i32> {
    Err(-1)
}
pub fn file_open(_grant: u64, _writable: bool, _name: &str) -> Result<u64, i32> {
    Err(-1)
}
pub fn file_open_existing(_grant: u64, _name: &str) -> Result<u64, i32> {
    Err(-1)
}
pub fn file_write(_handle: u64, _offset: u64, _bytes: &[u8]) -> Result<(), i32> {
    Err(-1)
}
pub fn file_sync(_handle: u64) -> Result<(), i32> {
    Ok(())
}
pub fn file_close(_handle: u64) -> Result<(), i32> {
    Ok(())
}
pub fn file_replace(_grant: u64, _src: &str, _dst: &str, _durable: bool) -> Result<(), i32> {
    Err(-1)
}
pub fn launch_settings() -> Result<LaunchSettings, i32> {
    Ok(LaunchSettings {
        fullscreen: None,
        widescreen: None,
        render_scale: Some(2),
        antialiasing: Some(0),
        texture_lod: None,
        sharpening_percent: None,
        widescreen_hud: None,
        menu_hud_scale: None,
    })
}
pub fn window_state() -> Result<WindowState, i32> {
    Ok(WindowState {
        width: 640,
        height: 576,
        fullscreen: false,
        focused: true,
        closed: false,
    })
}
pub fn fullscreen(_enabled: bool) -> Result<(), i32> {
    Ok(())
}
pub fn image_create(_w: u32, _h: u32, _rgba: &[u8]) -> Result<u64, i32> {
    Ok(1)
}
pub fn image_release(_id: u64) -> Result<(), i32> {
    Ok(())
}
pub fn present(_clear: u32, _draws: &[ImageDraw]) -> Result<(), i32> {
    Ok(())
}
pub fn audio(_samples: &[i16], _channels: u32) -> Result<(), i32> {
    Ok(())
}
pub fn input_events() -> Result<Vec<InputEvent>, i32> {
    Ok(Vec::new())
}
pub fn gamepad(_player: u32) -> Result<Gamepad, i32> {
    Ok(Gamepad {
        device: 0,
        buttons: 0,
        left_x: 0,
        left_y: 0,
        right_x: 0,
        right_y: 0,
        left_trigger: 0,
        right_trigger: 0,
    })
}
pub fn monotonic() -> Result<(u64, u64), i32> {
    Ok((0, 0))
}
pub fn wait_until(_deadline: u64, _gen: u64) -> Result<(u64, u64, u32), i32> {
    Ok((0, 0, 0))
}
pub fn diagnostic_bytes(_level: u32, _code: u32, _bytes: &[u8]) -> Result<u64, i32> {
    Ok(0)
}
