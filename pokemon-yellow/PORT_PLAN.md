# Port plan and GamePKG constraints

## Source reality

`bryanthaboi/gen1recomp` is a LÖVE2D/Lua **recreation** with a ROM-data
extractor, not a C decompilation. The accepted interpretation is a faithful
Rust translation of that engine and its cache format. "100% accurate" therefore
means faithful to gen1recomp's behavior, not byte-identical Game Boy execution.

## Phases

1. **Foundation (done)** — native-services package, ROM grant import, SHA-1,
   input, fixed step, framebuffer, stats overlay, save/settings, window actions,
   launch-option readback.
2. **SIMD foundation (done)** — GamePKG 0.2.3 supplies reviewed fixed-width
   helpers (`simd_u32x4_*`, `simd_u32x8_*`, `simd_f32x4_*`, `simd_f32x8_*`)
   into the guest binding. SHA-1 scheduling and framebuffer clearing now use
   them; game logic remains paused per user instruction.
3. **Extraction (in progress)** — port `RomExtractor.lua`'s 17 Gen 1 stages into
   Rust, driven by the signed `tools/rom_manifest_yellow.json` address tables.
   All 17 extraction stages are implemented. The generated Lua tables and assets
   match the authoritative gen1recomp/Lua reference (19 tables, 653 assets).
4. **Core services** — `Data`, `StateStack`, `Renderer`, `Font`, `TextBox`,
   `Camera`, `Input`, `ChipSynth`/`ChipAudio` translated module-by-module.
5. **World and script** — maps, collision, warps, encounters, overworld
   controller, coroutine-style script execution replaced by explicit Rust state
   machines.
6. **Battle and UI** — damage, status, turn order, AI, party/bag/start menus.
7. **Parity harness** — compare screenshots/state transitions against
   gen1recomp drivers (`POKEPORT_DRIVER`) before declaring feature completion.

## GamePKG profile decision

The primary package is `gamepkg-native/` with `native_services = true` and a
`game_main()` entry. This was tested locally: the installed GamePKG 0.2.3 host
accepted the manifest, installed the signed package and built the native guest
without modifying GamePKG.

The older `gamepkg/` package remains on core-v1 Wasm as a reference baseline.
Its ordinary `native_tick` profile cannot declare `requires_rom`, so it cannot
be the final ROM-using native package.

The native manifest uses a 512 MiB hard memory limit. GamePKG 0.1.34+ charges
default process (128 MiB), graphics (128 MiB), media and reserved bytes (218 MiB)
against the signed hard limit; the earlier 256 MiB value was rejected at launch.

GamePKG 0.2.3 keeps the native-services audit/build model used by this package.
The injected 0.2.3 client API remains compatible (`grants`, `file_*`,
`window_state`, `wait_until`, `launch_settings`, framebuffer/audio calls).

## SIMD support status

GamePKG's source scanner still forbids architecture intrinsics, `unsafe`,
attributes and target-specific code in guest source. GamePKG 0.2.3 supplies
the reviewed helper: the generated compatibility client injects fixed-width
`simd_u32x4`, `simd_u32x8`, `simd_f32x4` and `simd_f32x8` operations with
compile-time SSE2/NEON/AVX2 selection and deterministic scalar fallbacks. No
CPUID result, pointer, intrinsic, runtime dispatch or `target_arch` token is
visible to guest source, and no GamePKG source change is required.

## Controls and launch options

- Backtick/grave toggles the stats overlay; the flag is stored in `settings.bin`.
- Alt+Enter toggles fullscreen through native-service window commands.
- Alt+F4 / window close ends the guest loop; the host owns process teardown.
- `--render-scale 2` is read from operation 67 and shown in the stats overlay.
  It is now guest-visible under native services.

## Guest source style rules

GamePKG scans all packaged `.rs` files. The code avoids:

- Cargo dependencies, build scripts, macros, attributes, `unsafe`, `extern`
- traits, closures, function pointers and indirect calls
- renamed/glob imports and forbidden `std` paths, including `process`
- local variable names that collide with function names (the scanner rejects
  a value path whose final segment matches any declared function name)
- allocation paths that import `RawVec::grow_one`; native guests use
  `Vec::with_capacity` + `resize` and fixed arrays instead
- `str` slicing and UTF-8 conversion helpers, which import
  `core::str::slice_error_fail` or `core::str::from_utf8`; the manifest reader
  operates on byte offsets and encodes characters with `char::encode_utf8`
