// Engine state and per-tick orchestration for the native-services profile.
// The host owns the window, timing source, ROM grant and save grant; the guest
// owns only deterministic game state.

pub struct Engine {
    pub frame: u32,
    pub stage: u32,
    pub rom: Vec<u8>,
    pub rom_size: u64,
    pub hash_ok: bool,
    pub extract_ok: bool,
    pub framebuffer: Vec<u8>,
    pub grants: crate::native::Grants,
    pub keyboard: [bool; 512],
    pub gb_previous: u8,
    pub stats_on: bool,
    pub settings_dirty: bool,
    pub closing: bool,
    pub accumulator: u64,
    pub last_us: u64,
    pub steps: u64,
    pub cursor_x: i32,
    pub cursor_y: i32,
    pub fps: u32,
    pub fps_accumulator: u64,
    pub fps_frames: u32,
    pub launch_scale: u8,
}

impl Engine {
    pub const fn new() -> Engine {
        Engine {
            frame: 0,
            stage: 0,
            rom: Vec::new(),
            rom_size: 0,
            hash_ok: false,
            extract_ok: false,
            framebuffer: Vec::new(),
            grants: crate::native::Grants { rom: 0, save: 0 },
            keyboard: [false; 512],
            gb_previous: 0,
            stats_on: false,
            settings_dirty: false,
            closing: false,
            accumulator: 0,
            last_us: 0,
            steps: 0,
            cursor_x: 72,
            cursor_y: 64,
            fps: 0,
            fps_accumulator: 0,
            fps_frames: 0,
            launch_scale: 0,
        }
    }

    pub fn run(&mut self) {
        self.grants = crate::native::collect_grants();
        if crate::native::load_settings(self.grants.save) != 0 {
            self.stats_on = true;
        }
        self.launch_scale = crate::native::launch_scale();

        let mut now = crate::native::clock_now();
        let mut generation = now.1;
        self.last_us = now.0;

        while !self.closing && !crate::native::window_closed() {
            let pad = crate::input::sample(&mut self.keyboard);
            if pad.toggle_stats {
                self.stats_on = !self.stats_on;
                self.settings_dirty = true;
            }
            if pad.toggle_fullscreen {
                crate::native::toggle_fullscreen();
            }
            if pad.close_request {
                self.closing = true;
                break;
            }

            if self.stage == 0 {
                self.try_import();
            }

            let mut delta = 0u64;
            if now.0 > self.last_us {
                delta = now.0 - self.last_us;
            }
            self.last_us = now.0;

            let count = crate::fixed_step::advance(&mut self.accumulator, delta, 100000u64);
            let mut index = 0u32;
            while index < count {
                self.step(pad.held);
                index += 1;
            }

            self.fps_accumulator += delta;
            self.fps_frames += 1;
            if self.fps_accumulator >= 1000000u64 {
                self.fps = self.fps_frames;
                self.fps_accumulator = 0;
                self.fps_frames = 0;
            }

            self.render();
            if self.settings_dirty {
                let flag = if self.stats_on { 1u8 } else { 0u8 };
                crate::native::save_settings(self.grants.save, flag);
                self.settings_dirty = false;
            }

            let deadline = now.0.saturating_add(16742u64);
            let next = match crate::native::wait_next(deadline, generation) {
                Some(value) => value,
                None => break,
            };
            now = next;
            generation = next.1;
            self.frame = self.frame.wrapping_add(1);
        }
    }

    fn try_import(&mut self) {
        if self.rom.len() == 0 {
            if !crate::native::read_rom(self.grants.rom, &mut self.rom) {
                return;
            }
            self.rom_size = self.rom.len() as u64;
        }
        self.hash_ok = crate::rom::hash_matches(&self.rom);
        if self.hash_ok {
            self.extract_ok = crate::extract::extract_run(self.grants.save, &self.rom);
            self.stage = 1;
        } else {
            self.stage = 2;
        }
        self.settings_dirty = true;
    }

    fn step(&mut self, held: u8) {
        let press = crate::input::pressed(held, self.gb_previous);
        self.gb_previous = held;
        if (held & crate::input::GB_LEFT) != 0 && self.cursor_x > 4 {
            self.cursor_x -= 1;
        }
        if (held & crate::input::GB_RIGHT) != 0 && self.cursor_x < 148 {
            self.cursor_x += 1;
        }
        if (held & crate::input::GB_UP) != 0 && self.cursor_y > 4 {
            self.cursor_y -= 1;
        }
        if (held & crate::input::GB_DOWN) != 0 && self.cursor_y < 132 {
            self.cursor_y += 1;
        }
        if (press & crate::input::GB_A) != 0 {
            self.cursor_x = 72;
            self.cursor_y = 64;
        }
        self.steps += 1;
    }

    fn render(&mut self) {
        crate::video::clear(&mut self.framebuffer, 0x000000ff);
        if self.stage == 0 {
            crate::video::text(
                &mut self.framebuffer,
                b"SELECT YELLOW ROM",
                16,
                64,
                1,
                0xf8c838ff,
            );
            crate::video::text(
                &mut self.framebuffer,
                b"NATIVE SERVICES",
                20,
                80,
                1,
                0xe0e0e0ff,
            );
        } else if self.stage == 1 {
            crate::video::text(
                &mut self.framebuffer,
                b"POKEMON YELLOW",
                28,
                16,
                2,
                0xf8c838ff,
            );
            crate::video::text(
                &mut self.framebuffer,
                b"ROM OK",
                12,
                40,
                1,
                0x64dcb4ff,
            );
            crate::video::text(
                &mut self.framebuffer,
                b"ROM ",
                12,
                55,
                1,
                0xe0e0e0ff,
            );
            crate::video::number(
                &mut self.framebuffer,
                self.rom_size as u32,
                40,
                55,
                1,
                0xe0e0e0ff,
            );
            if self.extract_ok {
                crate::video::text(
                    &mut self.framebuffer,
                    b"CACHE OK",
                    12,
                    70,
                    1,
                    0x64dcb4ff,
                );
            } else {
                crate::video::text(
                    &mut self.framebuffer,
                    b"CACHE FAIL",
                    12,
                    70,
                    1,
                    0xff8080ff,
                );
            }
            crate::video::rect(
                &mut self.framebuffer,
                self.cursor_x,
                self.cursor_y,
                8,
                8,
                0xff4080ff,
            );
            crate::video::text(
                &mut self.framebuffer,
                b"D-PAD MOVE  C RESET",
                2,
                124,
                1,
                0xa0a0a0ff,
            );
        } else {
            crate::video::text(
                &mut self.framebuffer,
                b"ROM HASH MISMATCH",
                12,
                64,
                1,
                0xff4040ff,
            );
            crate::video::text(
                &mut self.framebuffer,
                b"NEED CLEAN UE DUMP",
                12,
                80,
                1,
                0xe0e0e0ff,
            );
        }
        if self.stats_on {
            self.render_stats();
        }
        crate::video::show(&self.framebuffer);
    }

    fn render_stats(&mut self) {
        crate::video::rect(&mut self.framebuffer, 0, 0, 104, 42, 0x000000c0);
        crate::video::text(&mut self.framebuffer, b"FPS", 2, 2, 1, 0xf8c838ff);
        crate::video::number(&mut self.framebuffer, self.fps, 26, 2, 1, 0xffffffff);
        crate::video::text(&mut self.framebuffer, b"STEP", 2, 10, 1, 0xf8c838ff);
        crate::video::number(&mut self.framebuffer, self.steps as u32, 30, 10, 1, 0xffffffff);
        crate::video::text(&mut self.framebuffer, b"FRAME", 2, 18, 1, 0xf8c838ff);
        crate::video::number(&mut self.framebuffer, self.frame, 38, 18, 1, 0xffffffff);
        crate::video::text(&mut self.framebuffer, b"SCALE", 2, 26, 1, 0xf8c838ff);
        crate::video::number(&mut self.framebuffer, self.launch_scale as u32, 38, 26, 1, 0xffffffff);
        crate::video::text(&mut self.framebuffer, b"X", 52, 26, 1, 0xe0e0e0ff);
        crate::video::text(&mut self.framebuffer, b"GRAVE TOGGLE", 2, 34, 1, 0xa0a0a0ff);
    }
}
