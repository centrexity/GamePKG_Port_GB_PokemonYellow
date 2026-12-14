# Pokemon Yellow → GamePKG (Rust port)

Dependency-free Rust port of [gen1recomp](https://github.com/bryanthaboi/gen1recomp)'s
Pokemon Yellow engine on [GamePKG](https://github.com/centrexity/GamePKG).

## Current status

Two package profiles are present:

| Directory | Profile | Entry | Status |
| --- | --- | --- | --- |
| `pokemon-yellow/` | `native_services = true` | `game_main()` | native-services port; source build gate passes on GamePKG 0.2.3 |
| `gamepkg/` | core-v1 Wasm | `game_tick(input, state)` | retained as a working reference baseline |

The native-services package now has the Phase 0 foundation:

- zero Cargo dependencies; only `std` plus the host-injected `gamepkg` client
- player-supplied ROM via a native ROM grant (`file_size` + `file_rom_view`)
- streaming SHA-1 verification against the accepted clean Yellow (UE) dump
  (`cc7d03262ebfaf2f06772c1a480c7d9d5f4a38e1`)
- fixed-step clock derived from `4194304 / 70224`
- keyboard + controller input using native USB HID key codes and gamepad bits
- 160×144 internal RGBA framebuffer centred into the resizable physical window
- backtick (`` ` ``) stats overlay persisted in `settings.bin` on the save grant
- Alt+Enter fullscreen and Alt+F4 close handling
- resolved launch options via service operation 67 (`--render-scale`, etc.)
- signed 512 MiB hard memory budget, required by GamePKG 0.1.34+ native window
  process/graphics/media accounting
- fixed-width SIMD via GamePKG 0.1.38's injected compatibility helpers:
  SHA-1 message schedule (`u32x4` XOR/shift/or) and RGBA framebuffer clear
  (`u32x8` add), compiling to SSE2/NEON/AVX2 or the reviewed scalar fallback

The extraction pipeline is implemented (all 17 ROM extraction stages). It
streams the embedded Yellow ROM manifest through a scanner-safe byte-slice JSON
reader and `LuaWriter`-equivalent serializer, then writes the generated Lua
tables and assets to the save grant. All 19 generated Lua tables and 653
generated assets match the authoritative gen1recomp/Lua reference.

The playable game is **not ported yet**. The boot screen is a harness for
verifying ROM import, timing, input, rendering, saving, launch options, the
SIMD code path and the first cache-write stage. Game logic remains paused.

## Layout

```
pokemon-yellow/
  manifest.toml          native_services = true, [[roms]]
  source/
    Cargo.toml / Cargo.lock
    src/
      lib.rs             game_main entry point
      engine.rs          native loop / service orchestration
      native.rs          grants, ROM, save, timing, window wrappers
      input.rs           HID keyboard + gamepad to DMG buttons
      fixed_step.rs      deterministic 60 Hz stepping
      sha1.rs            streaming heap-growth-free SHA-1
      rom.rs             accepted ROM hash
      video.rs           160x144 framebuffer, font, native present
      json.rs            byte-slice manifest reader (no str conversion helpers)
      lua_writer.rs      gen1recomp LuaWriter-equivalent serializer
      cache.rs           save-grant cache writer
      extract.rs         ROM extraction (all 17 stages)
      manifest_data.rs   embedded Yellow ROM manifest (no ROM bytes)
  assets/
  shaders/main.slang
  thumbnail.png / LICENSE / CREDITS.md
```

## Build / test

```sh
gamepkg keygen --output ~/.local/keys/pokemon-yellow.key

# Native services (primary)
gamepkg pack pokemon-yellow -o pokemon-yellow.gamepkg \
  --key ~/.local/keys/pokemon-yellow.key
gamepkg verify pokemon-yellow.gamepkg
gamepkg install pokemon-yellow.gamepkg --trust-creator
GAMEPKG_SLANG_ROOT=/path/to/slang gamepkg build com.gamepkg.pokemon-yellow

# Core-v1 Wasm reference baseline
gamepkg pack gamepkg -o pokemon-yellow.gamepkg \
  --key ~/.local/keys/pokemon-yellow.key
gamepkg install pokemon-yellow.gamepkg --trust-creator
GAMEPKG_SLANG_ROOT=/path/to/slang gamepkg build com.pokemon.yellow.gamepkg --target wasm
gamepkg run com.pokemon.yellow.gamepkg --target wasm --frames 120 \
  --rom "Pokemon - Yellow Version (UE) [C][!].gbc"
```

Verified locally with `gamepkg` 0.2.3 (source build gate and isolated-home install/build/smoke run for `0.1.19`).

Native services require a real hardware Vulkan display; Xvfb fails with
`vulkan: No DRI3 support detected`. The signed manifest grants a 32 MiB save
quota (`hard_save_bytes = 33554432`) because the extracted cache is about
13 MiB. ROM smoke test:

```sh
DISPLAY=:0 timeout 240s gamepkg run com.gamepkg.pokemon-yellow \
  --windowed --rom "Pokemon - Yellow Version (UE) [C][!].gbc" --render-scale 2
```

The smoke test completed all 19 Lua tables and 653 generated assets in the
private save grant; every table matched gen1recomp's Lua output and every
asset matched the authoritative reference images.

## Rules and constraints

- 100% Rust source, no crates beyond the injected GamePKG compatibility module.
- No ROM data in the package; players select their own ROM in GamePKG.
- Native compiled guest, not a Game Boy emulator.
- Accuracy target is a faithful translation of gen1recomp's Lua architecture,
  not a new game implementation.
- No GamePKG source was changed. The temporary diagnostic edits in a `/tmp`
  clone were reverted.

See `PORT_PLAN.md` for staged engine work and the GamePKG 0.1.38 injected SIMD
helper contract.
