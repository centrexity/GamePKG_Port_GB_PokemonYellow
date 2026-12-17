// GamePKG 0.4.x `game_main` native services loop for Pokemon Yellow.
//
// Features:
// - Player-supplied Pokemon Yellow (UE) [C][!] ROM loaded via ROM grant + SHA-1 check
// - True static-recompiled Game Boy Color execution (zero emulation)
// - Launch options via `launch_settings()` (`--render-scale 1..4`, `--fullscreen`,
//   `--windowed`, `--aspect-ratio`, `--antialiasing`)
// - Independently resizable window scaling cleanly from the internal render
// - Backtick (`) stats overlay (persisted in `settings.bin`)
// - Alt+Enter fullscreen toggle, Alt+F4 clean immediate exit
// - Keyboard + Controller input
// - Exact 59.7275 Hz Game Boy pacing (`70224 / 4194304 s = 16_742_706 ns`)
// - 48 kHz stereo APU audio including Pikachu 1-bit PCM voice clips
// - Atomic 32 KiB battery SRAM save persistence (`sram.sav`)

use crate::gamepkg;

// Exact Game Boy frame period in nanoseconds: 70224 * 1_000_000_000 / 4_194_304
const FRAME_NS: u64 = 16_742_706;
const NS_PER_SEC: u64 = 1_000_000_000;

fn run_error_screen(msg1: &[u8], msg2: &[u8]) {
    let mut inp_state = crate::input::InputState::new();
    let mut buf = Vec::with_capacity(320 * 288 * 4);
    buf.resize(320 * 288 * 4, 0u8);
    crate::video::clear_rgba(&mut buf, 320, 288, 0x10141CFF);
    crate::overlay::draw_text_in(&mut buf, 320, 288, 24, 112, b"POKEMON YELLOW", 248, 200, 56);
    crate::overlay::draw_text_in(&mut buf, 320, 288, 24, 136, msg1, 255, 100, 100);
    crate::overlay::draw_text_in(&mut buf, 320, 288, 24, 156, msg2, 224, 224, 224);

    let (mut now_ns, mut clock_gen) = match gamepkg::monotonic() {
        Ok(v) => v,
        Err(_) => (0, 0),
    };
    loop {
        if let Ok(ws) = gamepkg::window_state() {
            if ws.closed {
                break;
            }
            let inp_sample = inp_state.sample();
            if inp_sample.toggle_fullscreen {
                crate::native::toggle_fullscreen();
            }
            if inp_sample.quit_now {
                break;
            }
            if let Ok(img) = gamepkg::image_create(320, 288, &buf) {
                let rect = crate::video::fit_aspect_rect(ws.width, ws.height, false);
                let draws = [gamepkg::ImageDraw {
                    image: img,
                    rect,
                    linear: false,
                    shader: None,
                }];
                let _ = gamepkg::present(0x0A0E14FF, &draws);
                let _ = gamepkg::image_release(img);
            }
        }
        let deadline = now_ns.saturating_add(FRAME_NS);
        match gamepkg::wait_until(deadline, clock_gen) {
            Ok((next_ns, next_gen, _)) => {
                now_ns = next_ns;
                clock_gen = next_gen;
            }
            Err(_) => break,
        }
    }
}

pub fn game_main() {
    let g_grants = crate::native::collect_grants();
    let rom_bytes = match crate::native::read_rom(g_grants.rom) {
        Some(b) => b,
        None => {
            let _ = gamepkg::diagnostic_bytes(
                3,
                1,
                b"Pokemon Yellow: no ROM grant supplied (select Pokemon - Yellow Version (UE) [C][!].gbc)",
            );
            run_error_screen(b"NO ROM SELECTED", b"SELECT YELLOW UE GBC");
            return;
        }
    };

    if !crate::rom::hash_matches(&rom_bytes) {
        let _ = gamepkg::diagnostic_bytes(
            3,
            2,
            b"Pokemon Yellow: ROM SHA-1 mismatch (expected clean Pokemon Yellow UE [C][!])",
        );
        run_error_screen(b"ROM HASH MISMATCH", b"NEED CLEAN YELLOW UE");
        return;
    }

    // Read launch options from GamePKG CLI / GUI configuration
    let mut render_scale: u32 = 2;
    let mut widescreen = false;
    let mut linear_filter = false;
    if let Ok(ls) = gamepkg::launch_settings() {
        if let Some(s) = ls.render_scale {
            render_scale = crate::video::clamp_scale(s as u32);
        }
        if let Some(ws) = ls.widescreen {
            widescreen = ws;
        }
        if let Some(aa) = ls.antialiasing {
            linear_filter = aa != 0;
        }
        if let Some(want_fs) = ls.fullscreen {
            if let Ok(ws) = gamepkg::window_state() {
                if ws.fullscreen != want_fs {
                    let _ = gamepkg::fullscreen(want_fs);
                }
            }
        }
    }

    let mut stats_visible = crate::native::load_settings(g_grants.save) != 0;
    let mut settings_dirty = false;

    // Boot in Game Boy Color mode (A = 0x11) for full authentic CGB palettes
    let mut machine = crate::gb::Gb::new(rom_bytes, true);
    let _ = crate::native::load_sram(g_grants.save, &mut machine.sram);
    machine.sram_dirty = false;

    let (int_w, int_h) = crate::video::internal_dims(render_scale);
    let mut rgba_buf = Vec::with_capacity(int_w * int_h * 4);
    rgba_buf.resize(int_w * int_h * 4, 0u8);
    let mut overlay_buf = Vec::with_capacity(crate::overlay::OVERLAY_BYTES);
    overlay_buf.resize(crate::overlay::OVERLAY_BYTES, 0u8);

    let mut inp_state = crate::input::InputState::new();
    let (mut now_ns, mut clock_gen) = match gamepkg::monotonic() {
        Ok(v) => v,
        Err(_) => (0, 0),
    };
    let mut next_frame_ns = now_ns;
    let mut fps_window_start = now_ns;
    let mut fps_frames = 0u32;
    let mut fps_display = 60u32;
    let mut sram_flush_cooldown = 0u32;

    loop {
        let ws = match gamepkg::window_state() {
            Ok(v) => v,
            Err(_) => break,
        };
        if ws.closed {
            break;
        }

        let inp_sample = inp_state.sample();
        if inp_sample.toggle_stats {
            stats_visible = !stats_visible;
            settings_dirty = true;
        }
        if inp_sample.toggle_fullscreen {
            crate::native::toggle_fullscreen();
        }
        if inp_sample.quit_now {
            break;
        }

        let work_start_ns = match gamepkg::monotonic() {
            Ok((t, _)) => t,
            Err(_) => now_ns,
        };

        // Run one exact Game Boy frame (70,224 T-cycles, statically compiled)
        machine.set_buttons(inp_sample.held);
        machine.run_frame();

        // Submit 48 kHz stereo PCM audio
        let pcm_len = machine.apu.finish_frame_pcm();
        if pcm_len >= 2 {
            crate::native::submit_stereo_audio(&machine.apu.pcm_out[..pcm_len]);
        }

        // SIMD-scale 160x144 PPU framebuffer to internal resolution `(160*scale) x (144*scale)`
        crate::video::scale_frame_rgba(&machine.ppu.front_frame, render_scale, &mut rgba_buf);

        let work_end_ns = match gamepkg::monotonic() {
            Ok((t, _)) => t,
            Err(_) => work_start_ns,
        };
        let work_ns = work_end_ns.saturating_sub(work_start_ns);
        let last_frame_tenths = (work_ns / 100_000) as u32; // 0.1 ms units

        // Update FPS counter once per second
        fps_frames += 1;
        let fps_elapsed = work_end_ns.saturating_sub(fps_window_start);
        if fps_elapsed >= NS_PER_SEC {
            fps_display = ((fps_frames as u64) * NS_PER_SEC / fps_elapsed) as u32;
            fps_frames = 0;
            fps_window_start = work_end_ns;
        }

        // Present internal render cleanly scaled into the independently resizable window
        if let Ok(frame_img) = gamepkg::image_create(int_w as u32, int_h as u32, &rgba_buf) {
            let dest_rect = crate::video::fit_aspect_rect(ws.width, ws.height, widescreen);
            let game_draw = gamepkg::ImageDraw {
                image: frame_img,
                rect: dest_rect,
                linear: linear_filter,
                shader: None,
            };

            if stats_visible {
                let stats = crate::overlay::OverlayStats {
                    frame_ms_tenths: last_frame_tenths,
                    fps: fps_display,
                    rom_bank: machine.effective_rom_bank(),
                    frame: machine.total_frames,
                    scale: render_scale,
                    internal_w: int_w as u32,
                    internal_h: int_h as u32,
                    win_w: ws.width,
                    win_h: ws.height,
                };
                crate::overlay::render_overlay_rgba(&stats, &mut overlay_buf);
                if let Ok(ov_img) = gamepkg::image_create(
                    crate::overlay::OVERLAY_W as u32,
                    crate::overlay::OVERLAY_H as u32,
                    &overlay_buf,
                ) {
                    let draws = [
                        game_draw,
                        gamepkg::ImageDraw {
                            image: ov_img,
                            rect: [
                                8.0,
                                8.0,
                                crate::overlay::OVERLAY_W as f32,
                                crate::overlay::OVERLAY_H as f32,
                            ],
                            linear: false,
                            shader: None,
                        },
                    ];
                    let _ = gamepkg::present(0x080A0EFF, &draws);
                    let _ = gamepkg::image_release(ov_img);
                } else {
                    let draws = [game_draw];
                    let _ = gamepkg::present(0x080A0EFF, &draws);
                }
            } else {
                let draws = [game_draw];
                let _ = gamepkg::present(0x080A0EFF, &draws);
            }
            let _ = gamepkg::image_release(frame_img);
        }

        // Persist settings & dirty battery SRAM
        if settings_dirty {
            let flag = if stats_visible { 1u8 } else { 0u8 };
            crate::native::save_settings(g_grants.save, flag);
            settings_dirty = false;
        }
        if machine.sram_dirty {
            sram_flush_cooldown += 1;
            if sram_flush_cooldown >= 120 || !machine.ram_enable {
                if crate::native::save_sram(g_grants.save, &machine.sram) {
                    machine.sram_dirty = false;
                }
                sram_flush_cooldown = 0;
            }
        } else {
            sram_flush_cooldown = 0;
        }

        // Exact 59.7275 Hz frame pacing
        next_frame_ns = next_frame_ns.saturating_add(FRAME_NS);
        if next_frame_ns <= work_end_ns {
            // Catch up if host paused/resumed
            if work_end_ns.saturating_sub(next_frame_ns) > FRAME_NS * 4 {
                next_frame_ns = work_end_ns.saturating_add(FRAME_NS);
            }
        }
        let max_wait = work_end_ns.saturating_add(500_000_000);
        let target = if next_frame_ns > max_wait {
            max_wait
        } else {
            next_frame_ns
        };
        match gamepkg::wait_until(target, clock_gen) {
            Ok((next_ns, next_gen, _)) => {
                now_ns = next_ns;
                clock_gen = next_gen;
            }
            Err(_) => break,
        }
    }

    // Flush any remaining dirty battery SRAM cleanly before exit
    if machine.sram_dirty {
        let _ = crate::native::save_sram(g_grants.save, &machine.sram);
    }
}
