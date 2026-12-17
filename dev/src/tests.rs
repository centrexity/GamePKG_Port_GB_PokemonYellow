// Comprehensive unit, accuracy, SIMD, audio, save/load, and playthrough tests
// for the statically recompiled Pokemon Yellow port.

use crate::{apu, gb, input, overlay, ppu, rom, sha1, video};
use std::fs;
use std::path::Path;

const DEFAULT_ROM: &str = r"C:\Users\User\Games\ROMs\Pokemon - Yellow Version (UE) [C][!].gbc";

fn load_yellow_rom() -> Option<Vec<u8>> {
    if Path::new(DEFAULT_ROM).exists() {
        fs::read(DEFAULT_ROM).ok()
    } else {
        None
    }
}

#[test]
fn cgb_hardware_color_correction_matches_cgb001_curve() {
    // Pure white (31,31,31) -> (255,255,255)
    assert_eq!(ppu::cgb_rgb555_to_rgba(0xFF, 0x7F), 0xFFFFFFFF);
    // Pure black (0,0,0) -> (0,0,0)
    assert_eq!(ppu::cgb_rgb555_to_rgba(0x00, 0x00), 0x000000FF);
    // Pikachu yellow (31,31,0 = 0x03FF) -> warm golden (255,213,0) on CGB-001
    assert_eq!(ppu::cgb_rgb555_to_rgba(0xFF, 0x03), 0xFFD500FF);
    // Pikachu red cheeks (31,0,0 = 0x001F) -> vibrant crimson (255,0,0)
    assert_eq!(ppu::cgb_rgb555_to_rgba(0x1F, 0x00), 0xFF0000FF);
    // Pallet Town color 1 (23,17,31 = 0x7E37) -> soft pastel (225,195,255)
    assert_eq!(ppu::cgb_rgb555_to_rgba(0x37, 0x7E), 0xE1C3FFFF);
    // HP bar emerald green (0,31,0 = 0x03E0) -> (0,213,0)
    assert_eq!(ppu::cgb_rgb555_to_rgba(0xE0, 0x03), 0x00D500FF);
}

#[test]
fn sha1_matches_official_yellow_vector() {
    // Standard FIPS 180-4 SHA-1 test vector ("abc")
    let d = sha1::digest(b"abc");
    let expected: [u8; 20] = [
        0xa9, 0x99, 0x3e, 0x36, 0x47, 0x06, 0x81, 0x6a, 0xba, 0x3e, 0x25, 0x71, 0x78, 0x50,
        0xc2, 0x6c, 0x9c, 0xd0, 0xd8, 0x9d,
    ];
    assert_eq!(d, expected);
}

#[test]
fn sm83_alu_daa_and_cb_flags_exact() {
    let mut g = gb::Gb::new(vec![0u8; 0x8000], true);
    // Test BCD addition: 0x15 + 0x27 = 0x3C -> DAA -> 0x42
    g.a = 0x15;
    g.alu_add(0x27);
    assert_eq!(g.a, 0x3C);
    g.op_daa();
    assert_eq!(g.a, 0x42);
    assert!(!g.flag_c());
    assert!(!g.flag_h());

    // Test BCD addition overflow: 0x99 + 0x01 = 0x9A -> DAA -> 0x00, Z=1, C=1
    g.a = 0x99;
    g.alu_add(0x01);
    g.op_daa();
    assert_eq!(g.a, 0x00);
    assert!(g.flag_z());
    assert!(g.flag_c());

    // Test BCD subtraction: 0x42 - 0x15 = 0x2D -> DAA -> 0x27
    g.a = 0x42;
    g.alu_sub(0x15);
    g.op_daa();
    assert_eq!(g.a, 0x27);
    assert!(g.flag_n());
    assert!(!g.flag_c());

    // Test ADD SP, e8 half-carry/carry rules (unsigned low byte)
    g.sp = 0x00FF;
    let res = g.alu_add_sp(0x01);
    assert_eq!(res, 0x0100);
    assert!(!g.flag_z());
    assert!(!g.flag_n());
    assert!(g.flag_h());
    assert!(g.flag_c());

    // Test CB SWAP & BIT
    let sw = g.cb_swap(0x3A);
    assert_eq!(sw, 0xA3);
    assert!(!g.flag_z());
    g.cb_bit(7, 0x80);
    assert!(!g.flag_z());
    assert!(g.flag_h());
    g.cb_bit(6, 0x80);
    assert!(g.flag_z());
}

#[test]
fn mbc5_rom_and_sram_banking() {
    let mut rom_data = vec![0u8; 64 * 0x4000];
    rom_data[0x0000] = 0xAA;
    rom_data[5 * 0x4000] = 0x55;
    rom_data[63 * 0x4000] = 0x99;
    let mut g = gb::Gb::new(rom_data, true);

    assert_eq!(g.read8(0x0000), 0xAA);
    g.write8(0x2000, 5);
    assert_eq!(g.effective_rom_bank(), 5);
    assert_eq!(g.read8(0x4000), 0x55);
    g.write8(0x2000, 63);
    assert_eq!(g.effective_rom_bank(), 63);
    assert_eq!(g.read8(0x4000), 0x99);

    // SRAM disabled by default
    g.write8(0xA000, 0x42);
    assert_eq!(g.read8(0xA000), 0xFF);
    assert!(!g.sram_dirty);

    // Enable SRAM + test bank 0 vs bank 1
    g.write8(0x0000, 0x0A);
    g.write8(0x4000, 0);
    g.write8(0xA000, 0x11);
    g.write8(0x4000, 1);
    g.write8(0xA000, 0x22);
    assert!(g.sram_dirty);
    g.write8(0x4000, 0);
    assert_eq!(g.read8(0xA000), 0x11);
    g.write8(0x4000, 1);
    assert_eq!(g.read8(0xA000), 0x22);
}

#[test]
fn simd_scaler_1x_to_4x_pixel_exact() {
    let mut src = vec![0u32; video::NATIVE_W * video::NATIVE_H];
    for y in 0..video::NATIVE_H {
        for x in 0..video::NATIVE_W {
            let r = (x as u32) & 0xFF;
            let g = (y as u32) & 0xFF;
            let b = ((x ^ y) as u32) & 0xFF;
            src[y * video::NATIVE_W + x] = (r << 24) | (g << 16) | (b << 8) | 0xFF;
        }
    }
    for scale in 1..=4u32 {
        let mut dst = Vec::new();
        video::scale_frame_rgba(&src, scale, &mut dst);
        let (w, h) = video::internal_dims(scale);
        assert_eq!(dst.len(), w * h * 4);
        let s = scale as usize;
        // Spot check corners and interior pixels across every replicated subpixel
        for &(nx, ny) in &[(0, 0), (159, 0), (0, 143), (159, 143), (73, 55)] {
            let expected = src[ny * video::NATIVE_W + nx];
            let er = ((expected >> 24) & 0xFF) as u8;
            let eg = ((expected >> 16) & 0xFF) as u8;
            let eb = ((expected >> 8) & 0xFF) as u8;
            for dy in 0..s {
                for dx in 0..s {
                    let off = ((ny * s + dy) * w + (nx * s + dx)) * 4;
                    assert_eq!(&dst[off..off + 4], &[er, eg, eb, 0xFF]);
                }
            }
        }
    }
}

#[test]
fn aspect_rect_resizable_window_preserves_gb_aspect() {
    // 10:9 native aspect inside 1920x1080 -> pillarboxed horizontally
    let r = video::fit_aspect_rect(1920, 1080, false);
    assert!((r[3] - 1080.0).abs() < 0.01);
    assert!((r[2] - 1200.0).abs() < 0.01);
    assert!((r[0] - 360.0).abs() < 0.01);
    assert!(r[1].abs() < 0.01);

    // Tall window 400x800 -> letterboxed vertically
    let r2 = video::fit_aspect_rect(400, 800, false);
    assert!((r2[2] - 400.0).abs() < 0.01);
    assert!((r2[3] - 360.0).abs() < 0.01);
    assert!((r2[1] - 220.0).abs() < 0.01);
}

#[test]
fn input_keyboard_and_gamepad_mapping() {
    let mut inp = input::InputState::new();
    inp.keys[input::HID_Z as usize] = true;
    inp.keys[input::HID_RIGHT as usize] = true;
    inp.keys[input::HID_ENTER as usize] = true;
    assert_eq!(
        inp.keyboard_gb_mask(),
        gb::BTN_A | gb::BTN_RIGHT | gb::BTN_START
    );

    // Alt held suppresses GB Start so Alt+Enter doesn't trigger Start in-game!
    inp.left_alt = true;
    assert_eq!(inp.keyboard_gb_mask(), gb::BTN_A | gb::BTN_RIGHT);

    let pad = crate::gamepkg::Gamepad {
        device: 1,
        buttons: (1 << 12) | (1 << 4) | 1, // A + Start + Up
        left_x: -20000,                    // Left
        left_y: 0,
        right_x: 0,
        right_y: 0,
        left_trigger: 0,
        right_trigger: 0,
    };
    assert_eq!(
        input::gamepad_gb_mask(&pad),
        gb::BTN_A | gb::BTN_START | gb::BTN_UP | gb::BTN_LEFT
    );
}

#[test]
fn overlay_renders_nonzero_border_and_glyphs() {
    let stats = overlay::OverlayStats {
        frame_ms_tenths: 14,
        fps: 60,
        rom_bank: 0x0F,
        frame: 1234,
        scale: 2,
        internal_w: 320,
        internal_h: 288,
        win_w: 1280,
        win_h: 720,
    };
    let mut buf = vec![0u8; overlay::OVERLAY_BYTES];
    overlay::render_overlay_rgba(&stats, &mut buf);
    // Border pixel at (0,0) is Pikachu gold
    assert_eq!(&buf[0..4], &[248, 200, 56, 230]);
    // Must contain bright text pixels
    let text_px = buf
        .chunks_exact(4)
        .filter(|p| p[0] == 248 && p[1] == 224 && p[2] == 72)
        .count();
    assert!(text_px > 50);
}

#[test]
fn apu_generates_audio_samples_and_wave_pcm() {
    let mut a = apu::Apu::new();
    // Enable APU, max vol, route ch3 to L+R
    a.write_reg(0xFF26, 0x80);
    a.write_reg(0xFF24, 0x77);
    a.write_reg(0xFF25, 0x44);
    for addr in 0xFF30..=0xFF3F {
        a.write_reg(addr, 0xFF);
    }
    a.write_reg(0xFF1A, 0x80);
    a.write_reg(0xFF1C, 0x20);
    a.write_reg(0xFF1D, 0xFF);
    a.write_reg(0xFF1E, 0x87);

    // Toggle DAC like Pikachu 1-bit PCM!
    for i in 0..40 {
        a.write_reg(0xFF1A, if i % 2 == 0 { 0x80 } else { 0x00 });
        a.step(400);
    }
    let len = a.finish_frame_pcm();
    assert!(len >= 300);
    let peak = a.pcm_out[..len]
        .iter()
        .map(|s| s.unsigned_abs())
        .max()
        .unwrap_or(0);
    assert!(peak > 1000, "expected audible wave/PCM signal, peak={}", peak);
}

#[test]
fn yellow_rom_boots_intro_title_new_game_deterministically() {
    let rom_bytes = match load_yellow_rom() {
        Some(b) => b,
        None => return,
    };
    assert!(rom::hash_matches(&rom_bytes));

    let run_once = || -> (u32, u32, usize, usize, u64, u16) {
        let mut g = gb::Gb::new(rom_bytes.clone(), true);
        let mut h_intro = 0u32;
        let mut h_title = 0u32;
        let mut red_cheek_px = 0usize;
        let mut peak = 0u16;
        for f in 0..930u32 {
            let btn = if f == 820 || f == 821 { gb::BTN_START } else { 0 };
            g.set_buttons(btn);
            g.run_frame();
            let n = g.apu.finish_frame_pcm();
            for &s in &g.apu.pcm_out[..n] {
                let abs = s.unsigned_abs();
                if abs > peak {
                    peak = abs;
                }
            }
            if f == 360 {
                let mut h = 0x811c9dc5u32;
                for &px in &g.ppu.front_frame {
                    h ^= px;
                    h = h.wrapping_mul(0x01000193);
                }
                h_intro = h;
            }
            if f == 920 {
                let mut h = 0x811c9dc5u32;
                for &px in &g.ppu.front_frame {
                    h ^= px;
                    h = h.wrapping_mul(0x01000193);
                    let r = (px >> 24) & 0xFF;
                    let gr = (px >> 16) & 0xFF;
                    let b = (px >> 8) & 0xFF;
                    if r > 200 && gr < 80 && b < 80 {
                        red_cheek_px += 1;
                    }
                }
                h_title = h;
            }
        }
        let mut seen = std::collections::HashSet::new();
        for &px in &g.ppu.front_frame {
            seen.insert(px);
        }
        (h_intro, h_title, seen.len(), red_cheek_px, g.uncompiled_hits, peak)
    };

    let (i1, t1, colors1, red1, uncomp1, peak1) = run_once();
    let (i2, t2, colors2, red2, uncomp2, peak2) = run_once();
    assert_eq!(uncomp1, 0, "must have zero uncompiled hits");
    assert_eq!(uncomp2, 0);
    assert_eq!(i1, i2, "intro frame must be bit-identical across runs");
    assert_eq!(t1, t2, "title frame must be bit-identical across runs");
    assert!(colors1 >= 6, "CGB Title Screen should have >=6 rich colors, got {}", colors1);
    assert!(red1 >= 40, "CGB HDMA must render Pikachu's red cheeks on Title Screen, red_px={}", red1);
    assert_eq!(colors1, colors2);
    assert_eq!(red1, red2);
    assert!(peak1 > 2000, "title music / Pikachu cry must be audible, peak={}", peak1);
    assert_eq!(peak1, peak2);
}

#[test]
fn yellow_new_game_reaches_playable_overworld_and_saves_sram() {
    let rom_bytes = match load_yellow_rom() {
        Some(b) => b,
        None => return,
    };
    let mut g = gb::Gb::new(rom_bytes.clone(), true);

    let mut moved_to_5_1 = false;
    let mut moved_to_1_7 = false;
    let mut reached_1f = false;

    for f in 0..7600u32 {
        let mut btn = 0u8;
        if f == 820 || f == 821 {
            btn |= gb::BTN_START; // Skip intro -> Title Screen
        } else if f == 950 || f == 951 {
            btn |= gb::BTN_START; // Title Screen -> Pikachu Cry -> Main Menu
        } else if f == 1120 || f == 1121 {
            btn |= gb::BTN_A; // Select NEW GAME
        } else if f >= 1160 && f < 4100 {
            if (f % 12) < 3 {
                btn |= gb::BTN_A;
            }
        } else if f >= 4200 && f < 4450 {
            btn |= gb::BTN_RIGHT;
        } else if f >= 4450 && f < 4700 {
            btn |= gb::BTN_UP; // Reaches (5,1) in Red's House 2F
        } else if f >= 4770 && f < 4900 {
            btn |= gb::BTN_RIGHT; // Walk right onto stairs at (7,1) -> warp to Red's House 1F (map 0x25)!
        } else if f >= 5050 && f < 5200 {
            btn |= gb::BTN_DOWN; // Walk down in Red's House 1F
        } else if f == 5300 || f == 5301 {
            btn |= gb::BTN_START; // Open Start Menu
        } else if matches!(f, 5350 | 5351 | 5380 | 5381 | 5410 | 5411) {
            btn |= gb::BTN_DOWN; // Move cursor to SAVE (index 3)
        } else if matches!(f, 5460 | 5461 | 5560 | 5561 | 5660 | 5661 | 5760 | 5761) {
            btn |= gb::BTN_A; // Confirm SAVE -> YES -> "saved the game!"
        }

        g.set_buttons(btn);
        g.run_frame();
        let _ = g.apu.finish_frame_pcm();
        assert_eq!(
            g.uncompiled_hits, 0,
            "uncompiled hit at frame {} bank=0x{:02X} pc=0x{:04X}",
            f, g.last_uncompiled_bank, g.last_uncompiled_pc
        );

        let cur_map = g.wram[0xD35D - 0xC000];
        let y = g.wram[0xD360 - 0xC000];
        let x = g.wram[0xD361 - 0xC000];
        if cur_map == 0x26 && x == 5 && y == 1 {
            moved_to_5_1 = true;
        }
        if cur_map == 0x25 {
            reached_1f = true;
            if y > 1 {
                moved_to_1_7 = true;
            }
        }
    }

    assert!(moved_to_5_1, "expected player to walk to (5,1) in Red's House 2F");
    assert!(reached_1f, "expected player to warp downstairs to Red's House 1F (map 0x25)");
    assert!(moved_to_1_7, "expected player to walk inside Red's House 1F");
    assert!(g.sram_dirty, "expected battery SRAM to be written on save");

    // Verify SRAM save/load round-trip: boot a brand-new Gb with the saved 32 KiB SRAM!
    // On Main Menu, CONTINUE should now be item 0, so pressing A loads our saved game right back into map 0x25!
    let saved_sram = g.sram.clone();
    let mut g2 = gb::Gb::new(rom_bytes, true);
    g2.load_sram(&saved_sram);
    for f in 0..1700u32 {
        let mut btn = 0u8;
        if f == 820 || f == 821 || f == 950 || f == 951 {
            btn |= gb::BTN_START;
        } else if f == 1120 || f == 1121 || f == 1240 || f == 1241 {
            btn |= gb::BTN_A; // CONTINUE -> confirm player info -> load saved map!
        }
        g2.set_buttons(btn);
        g2.run_frame();
        let _ = g2.apu.finish_frame_pcm();
        assert_eq!(g2.uncompiled_hits, 0);
    }
    let loaded_map = g2.wram[0xD35D - 0xC000];
    assert_eq!(
        loaded_map, 0x25,
        "CONTINUE from saved SRAM must restore Red's House 1F (0x25), got 0x{:02X}",
        loaded_map
    );
}

#[test]
fn yellow_full_pallet_town_wild_pikachu_oaks_lab_and_rival_battle() {
    let rom_bytes = match load_yellow_rom() {
        Some(b) => b,
        None => return,
    };
    let mut g = gb::Gb::new(rom_bytes, true);
    let mut saw_pallet = false;
    let mut saw_wild_battle = false;
    let mut saw_oaks_lab = false;
    let mut saw_pikachu_party = false;
    let mut saw_rival_battle = false;
    let mut finished_rival_battle = false;

    for f in 0..17500u32 {
        let cur_map = g.wram[0xD35D - 0xC000];
        let y = g.wram[0xD360 - 0xC000];
        let x = g.wram[0xD361 - 0xC000];
        let in_battle = g.wram[0xD056 - 0xC000];
        let party_count = g.wram[0xD162 - 0xC000];

        let mut btn = 0u8;
        if f == 820 || f == 821 || f == 950 || f == 951 {
            btn |= gb::BTN_START;
        } else if f == 1120 || f == 1121 {
            btn |= gb::BTN_A;
        } else if f >= 1160 && f < 4100 {
            if (f % 12) < 3 {
                btn |= gb::BTN_A;
            }
        } else if f < 4200 {
            // Wait for intro fade-in
        } else if cur_map == 0x26 {
            if y > 1 {
                if x < 5 { btn |= gb::BTN_RIGHT; } else { btn |= gb::BTN_UP; }
            } else {
                btn |= gb::BTN_RIGHT;
            }
        } else if cur_map == 0x25 {
            if y < 6 {
                btn |= gb::BTN_DOWN;
            } else if x > 3 {
                btn |= gb::BTN_LEFT;
            } else {
                btn |= gb::BTN_DOWN;
            }
        } else if cur_map == 0x00 {
            if in_battle != 0 {
                if (f % 10) < 3 { btn |= gb::BTN_A; }
            } else if x < 10 {
                btn |= gb::BTN_RIGHT;
            } else if y > 0 {
                btn |= gb::BTN_UP;
            }
            if (f % 16) < 2 { btn |= gb::BTN_A; }
        } else if cur_map == 0x28 {
            if in_battle != 0 {
                if (f % 10) < 3 { btn |= gb::BTN_A; }
            } else if party_count == 0 {
                if y < 4 {
                    btn |= gb::BTN_DOWN;
                } else if x < 7 {
                    btn |= gb::BTN_RIGHT;
                } else if x > 7 {
                    btn |= gb::BTN_LEFT;
                } else {
                    btn |= gb::BTN_UP;
                }
                if (f % 10) < 3 { btn |= gb::BTN_A; }
            } else if (f % 16) < 3 {
                btn |= gb::BTN_B;
            } else if x > 5 {
                btn |= gb::BTN_LEFT;
            } else if y < 8 {
                btn |= gb::BTN_DOWN;
            }
        }

        g.set_buttons(btn);
        g.run_frame();
        let _ = g.apu.finish_frame_pcm();
        assert_eq!(
            g.uncompiled_hits, 0,
            "uncompiled hit at frame {} bank=0x{:02X} pc=0x{:04X}",
            f, g.last_uncompiled_bank, g.last_uncompiled_pc
        );

        let cur_map2 = g.wram[0xD35D - 0xC000];
        let in_battle2 = g.wram[0xD056 - 0xC000];
        let party2 = g.wram[0xD162 - 0xC000];
        if cur_map2 == 0x00 && f > 4800 { saw_pallet = true; }
        if in_battle2 == 1 { saw_wild_battle = true; }
        if cur_map2 == 0x28 && f > 6000 { saw_oaks_lab = true; }
        if party2 > 0 { saw_pikachu_party = true; }
        if in_battle2 == 2 { saw_rival_battle = true; }
        if saw_rival_battle && in_battle2 == 0 && cur_map2 == 0x28 {
            finished_rival_battle = true;
            break;
        }
    }

    assert!(saw_pallet, "expected to exit into Pallet Town (map 0x00)");
    assert!(saw_wild_battle, "expected Oak's Wild Pikachu battle (battle=1)");
    assert!(saw_oaks_lab, "expected Oak to escort player into Oak's Lab (map 0x28)");
    assert!(saw_pikachu_party, "expected to receive Starter Pikachu (party=1)");
    assert!(saw_rival_battle, "expected Rival Battle vs Eevee (battle=2)");
    assert!(finished_rival_battle, "expected to complete Rival Battle and return to Oak's Lab");
}
