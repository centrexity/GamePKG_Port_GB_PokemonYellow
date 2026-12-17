// Headless verification & deep playthrough harness for statically recompiled Pokemon Yellow.
use pokemon_yellow_guest::{gb, rom, video};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

fn write_ppm(path: &str, w: usize, h: usize, rgba: &[u8]) {
    let mut out = format!("P6\n{} {}\n255\n", w, h).into_bytes();
    out.reserve(w * h * 3);
    for px in rgba.chunks_exact(4) {
        out.push(px[0]);
        out.push(px[1]);
        out.push(px[2]);
    }
    fs::write(path, out).expect("write ppm");
}

fn frame_hash(frame: &[u32]) -> u32 {
    let mut h: u32 = 0x811c9dc5;
    for &px in frame {
        h ^= px;
        h = h.wrapping_mul(0x01000193);
    }
    h
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let rom_path = if args.len() >= 2 {
        PathBuf::from(&args[1])
    } else {
        PathBuf::from(r"C:\Users\User\Games\ROMs\Pokemon - Yellow Version (UE) [C][!].gbc")
    };
    let dump_dir = if args.len() >= 3 {
        Some(PathBuf::from(&args[2]))
    } else {
        None
    };

    let rom_bytes = fs::read(&rom_path).expect("read ROM");
    assert!(rom::hash_matches(&rom_bytes), "ROM SHA-1 mismatch");

    let mut g = gb::Gb::new(rom_bytes, true);
    let mut rgba_2x = Vec::new();
    if let Some(ref d) = dump_dir {
        fs::create_dir_all(d).ok();
    }

    let t0 = Instant::now();
    // Deep automated playthrough:
    // 1. Copyright -> Intro -> Title Screen -> Main Menu -> NEW GAME -> Oak's Intro
    // 2. Red's House 2F (0x26) -> Stairs -> Red's House 1F (0x25) -> Front Door
    // 3. Pallet Town (0x00) -> Tall Grass (x=10, y=1) -> Oak Rescue -> Wild Pikachu Battle!
    // 4. Oak's Lab (0x28) -> Receive Pikachu -> Rival Battle (Pikachu vs Eevee)!
    let mut dumped_pallet = false;
    let mut dumped_wild_battle = false;
    let mut wild_battle_frames = 0u32;
    let mut dumped_lab = false;
    let mut dumped_party = false;
    let mut dumped_rival_battle = false;
    let mut rival_battle_frames = 0u32;
    let mut saw_party_pikachu = false;

    for f in 0..22000u32 {
        let cur_map = g.wram[0xD35D - 0xC000];
        let y = g.wram[0xD360 - 0xC000];
        let x = g.wram[0xD361 - 0xC000];
        let in_battle = g.wram[0xD056 - 0xC000]; // wIsInBattle (1=wild, 2=trainer)
        let party_count = g.wram[0xD162 - 0xC000]; // wPartyCount

        let mut btn = 0u8;
        if f == 820 || f == 821 {
            btn |= gb::BTN_START; // Skip intro -> Title Screen
        } else if f == 950 || f == 951 {
            btn |= gb::BTN_START; // Title Screen -> Pikachu cry -> Main Menu
        } else if f == 1120 || f == 1121 {
            btn |= gb::BTN_A; // Select NEW GAME
        } else if f >= 1160 && f < 4100 {
            if (f % 12) < 3 {
                btn |= gb::BTN_A;
            }
        } else if f < 4200 {
            // Let intro finish fading into Red's House 2F
        } else if cur_map == 0x26 {
            // Red's House 2F: navigate from (3,6) -> (5,1) -> stairs at (7,1)
            if y > 1 {
                if x < 5 {
                    btn |= gb::BTN_RIGHT;
                } else {
                    btn |= gb::BTN_UP;
                }
            } else {
                btn |= gb::BTN_RIGHT;
            }
        } else if cur_map == 0x25 {
            // Red's House 1F: stairs at (7,1); exit mats at (2,7) & (3,7)
            if y < 6 {
                btn |= gb::BTN_DOWN;
            } else if x > 3 {
                btn |= gb::BTN_LEFT;
            } else {
                btn |= gb::BTN_DOWN;
            }
        } else if cur_map == 0x00 {
            // Pallet Town: walk from (5,6) -> (10,6) -> north to (10,1) to trigger Oak + Pikachu!
            if in_battle != 0 {
                if (f % 10) < 3 {
                    btn |= gb::BTN_A;
                }
            } else if x < 10 {
                btn |= gb::BTN_RIGHT;
            } else if y > 0 {
                btn |= gb::BTN_UP;
            }
            if (f % 16) < 2 {
                btn |= gb::BTN_A; // Advance Oak's dialogue when stopped
            }
        } else if cur_map == 0x28 {
            // Oak's Lab!
            if in_battle != 0 {
                // Rival battle: mash A to use FIGHT -> THUNDERSHOCK / GROWL!
                if (f % 10) < 3 {
                    btn |= gb::BTN_A;
                }
            } else if party_count == 0 {
                // Inside Oak's Lab: table with Pokeball is at (7,3); approach from y=4 then face UP at (7,4)!
                if y < 4 {
                    btn |= gb::BTN_DOWN;
                } else if x < 7 {
                    btn |= gb::BTN_RIGHT;
                } else if x > 7 {
                    btn |= gb::BTN_LEFT;
                } else {
                    btn |= gb::BTN_UP;
                }
                if (f % 10) < 3 {
                    btn |= gb::BTN_A;
                }
            } else {
                // We have Pikachu! Press B to decline nickname ("NO"), then walk down toward exit to trigger Rival battle!
                saw_party_pikachu = true;
                if (f % 16) < 3 {
                    btn |= gb::BTN_B;
                } else if x > 5 {
                    btn |= gb::BTN_LEFT;
                } else if y < 8 {
                    btn |= gb::BTN_DOWN;
                }
            }
        }

        g.set_buttons(btn);
        g.run_frame();
        let _ = g.apu.finish_frame_pcm();

        if g.uncompiled_hits > 0 {
            println!(
                "UNCOMPILED HIT at frame {}: bank=0x{:02X} pc=0x{:04X} map=0x{:02X} pos=({},{}) battle={} party={}",
                f,
                g.last_uncompiled_bank,
                g.last_uncompiled_pc,
                cur_map,
                x,
                y,
                in_battle,
                party_count
            );
            break;
        }

        let cur_map2 = g.wram[0xD35D - 0xC000];
        let in_battle2 = g.wram[0xD056 - 0xC000];
        let party2 = g.wram[0xD162 - 0xC000];
        if f >= 4000 && f % 1000 == 0 {
            println!(
                "TRACE f={:5}: map=0x{:02X} pos=({},{}) battle={} party={} bank=0x{:02X}",
                f,
                cur_map2,
                g.wram[0xD361 - 0xC000],
                g.wram[0xD360 - 0xC000],
                in_battle2,
                party2,
                g.effective_rom_bank()
            );
        }
        if in_battle2 == 1 {
            wild_battle_frames += 1;
        } else {
            wild_battle_frames = 0;
        }
        if in_battle2 == 2 {
            rival_battle_frames += 1;
        } else {
            rival_battle_frames = 0;
        }
        let mut dump_name: Option<&str> = None;
        if f == 920 {
            dump_name = Some("title_screen.ppm");
        } else if cur_map2 == 0x00 && !dumped_pallet && f > 5000 && x >= 6 {
            dumped_pallet = true;
            dump_name = Some("pallet_town.ppm");
        } else if cur_map2 == 0x00 && wild_battle_frames == 280 && !dumped_wild_battle {
            dumped_wild_battle = true;
            dump_name = Some("wild_pikachu_battle.ppm");
        } else if cur_map2 == 0x28 && !dumped_lab && f > 6000 {
            dumped_lab = true;
            dump_name = Some("oaks_lab.ppm");
        } else if cur_map2 == 0x28 && party2 > 0 && !dumped_party {
            dumped_party = true;
            dump_name = Some("got_pikachu.ppm");
        } else if rival_battle_frames == 700 && !dumped_rival_battle {
            dumped_rival_battle = true;
            dump_name = Some("rival_battle.ppm");
        }

        if let Some(name) = dump_name {
            println!(
                "MILESTONE {:24} @ frame {:5}: hash={:08X} bank=0x{:02X} map=0x{:02X} pos=({},{}) battle={} party={}",
                name,
                f,
                frame_hash(&g.ppu.front_frame),
                g.effective_rom_bank(),
                cur_map2,
                g.wram[0xD361 - 0xC000],
                g.wram[0xD360 - 0xC000],
                in_battle2,
                party2
            );
            if let Some(ref d) = dump_dir {
                video::scale_frame_rgba(&g.ppu.front_frame, 2, &mut rgba_2x);
                let p = d.join(name);
                write_ppm(p.to_str().unwrap(), 320, 288, &rgba_2x);
            }
        }
        if dumped_rival_battle && f > 18000 {
            break;
        }
    }

    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    println!(
        "Done {} frames in {:.1} ms ({:.3} ms/frame, {:.0} FPS), uncompiled_hits={}, pallet={}, wild_battle={}, lab={}, pikachu={}, rival_battle={}",
        g.total_frames,
        ms,
        ms / (g.total_frames.max(1) as f64),
        (g.total_frames as f64) * 1000.0 / ms,
        g.uncompiled_hits,
        dumped_pallet,
        dumped_wild_battle,
        dumped_lab,
        saw_party_pikachu,
        dumped_rival_battle
    );

    // Benchmark SIMD framebuffer scaler at 1x, 2x, 3x, 4x (1000 frames each)
    let mut scale_buf = Vec::new();
    for scale in 1..=4u32 {
        let ts = Instant::now();
        for _ in 0..1000 {
            video::scale_frame_rgba(&g.ppu.front_frame, scale, &mut scale_buf);
        }
        let sms = ts.elapsed().as_secs_f64() * 1000.0;
        let (w, h) = video::internal_dims(scale);
        println!(
            "SIMD scale {}x ({}x{}): {:.3} ms/frame ({:.0} FPS)",
            scale,
            w,
            h,
            sms / 1000.0,
            1_000_000.0 / sms
        );
    }
}
