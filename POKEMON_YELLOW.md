# Pokemon Yellow for GamePKG

A 100% Rust, statically compiled, zero-emulation port of **Pokemon Yellow Version (UE) [C][!]** (Game Boy Color enhanced) to [GamePKG](https://github.com/centrexity/GamePKG) using the audited GamePKG 0.4.x native-services SDK (`game_main`) only.

The packaged guest (`pokemon-yellow/source/`) carries zero Cargo dependencies, zero C, zero `unsafe`, zero runtime opcode decoding, and zero bundled ROM assets. Your own clean `Pokemon - Yellow Version (UE) [C][!].gbc` ROM (`SHA-1: cc7d03262ebfaf2f06772c1a480c7d9d5f4a38e1`) is read in place through GamePKG's read-only ROM capability grant.

## Build and Run

```sh
gamepkg keygen -o /path/to/private/creator.key
gamepkg pack pokemon-yellow -o /path/to/pokemon-yellow.gamepkg --key /path/to/private/creator.key
gamepkg install /path/to/pokemon-yellow.gamepkg --trust-creator
gamepkg build com.gamepkg.pokemon-yellow --optimized
gamepkg run com.gamepkg.pokemon-yellow --rom "Pokemon - Yellow Version (UE) [C][!].gbc" --render-scale 2
```

Supported launch options (from CLI or `gamepkg configure-graphics` / GUI):
- `--render-scale 1|2|3|4`: true internal framebuffer resolution scaling (`160x144`, `320x288`, `480x432`, `640x576`; default `2`).
- `--windowed` / `--fullscreen`: initial window mode. The window is independently resizable and scales cleanly from the internal framebuffer while preserving aspect ratio.
- `--aspect-ratio 4:3|16:9`: native 10:9 Game Boy aspect ratio (default) or 16:9 presentation.
- `--antialiasing off|fxaa|smaa`: crisp nearest-neighbor scaling (`off`, default) or linear presentation filtering.

## Controls & Hotkeys

- **Stats overlay**: `` ` `` (backtick) toggles the live performance overlay (frame time, FPS, active ROM bank, frame counter, internal resolution/scale, and physical window size). Setting persists in `settings.bin`.
- **Fullscreen**: `Alt+Enter` toggles fullscreen (Game Boy `Start` is suppressed while `Alt` is held).
- **Quit immediately**: `Alt+F4` flushes dirty battery SRAM and exits cleanly.
- **Keyboard**:
  - D-Pad: Arrow keys or `W` / `A` / `S` / `D`
  - A: `Z` / `C` / `J`
  - B: `X` / `V` / `K` / `Space`
  - Start: `Enter`
  - Select: `Backspace` / `Right Shift` / `Tab`
- **Controller (Gamepad 0)**:
  - D-Pad / Left Analog Stick -> D-Pad
  - `A` / `X` -> Game Boy A
  - `B` / `Y` -> Game Boy B
  - `Start` -> Start, `Select` -> Select

## Architecture & Optimizations

- **Static Recompilation (`pokemon-yellow/source/src/recomp/`)**: Offline 100% Rust static recompiler (`dev/src/bin/recompiler.rs`) analyzes all 64 banks of Pokemon Yellow (vectors, recursive control flow, cross-block `Bankswitch` & local `Bankswitch` trampolines, `PredefPointers`, all 248 `MapHeaderPointers` + `MapScripts` + chained `TX_ASM` text scripts, `HiddenEventMaps`, `NPCMovementScriptPointerTables`, all 4 Audio Engines, and all 2/3/4/9-byte `jp hl` jump tables including `MoveEffectJumpTable` & `SpecialEffectPointers`) — producing **36 active banks, 20,968 basic blocks, 91,857 instructions, 159,314 SM83 code bytes** as dependency-free, GamePKG-scanner-clean native Rust functions. Zero SM83 instruction fetching or opcode decoding exists at runtime.
- **Cycle-Accurate GB/CGB Hardware Runtime**:
  - `gb.rs`: SM83 register/ALU/CB helpers, MBC5 mapper (64 ROM banks + 32 KiB 4-bank battery SRAM), Timer (`DIV`/`TIMA`/`TMA`/`TAC`), Joypad (`$FF00`), Serial (`$FF01`/`$FF02`), OAM DMA (`$FF46`), CGB GDMA/HDMA (`$FF51`–`$FF55`), and Interrupts.
  - `ppu.rs`: Tile-batched scanline Game Boy Color PPU with 16 KiB dual-bank VRAM (tiles + Bank 1 CGB attributes), 160-byte OAM (10-sprite limit), full 8×4 cached CGB BG & OBJ palettes with hardware-measured CGB-001 LCD color correction (SameBoy `MODERN_BALANCED` pure-integer LUT), window internal line counter, and edge-triggered STAT/LYC interrupts.
  - `apu.rs`: Event-driven T-cycle-accurate 4-channel Game Boy APU (Pulse 1+Sweep, Pulse 2, Wave + authentic Pikachu 1-bit PCM voice support, Noise) with cached DAC/mix state, GCD-reduced 32-bit exact 48 kHz box-averaging, high-pass DC filter, and GamePKG `simd_f32x8` stereo mixing.
- **Generic & SIMD Optimization**: Uses GamePKG's compile-time SIMD helpers (`simd_u32x4_*`, `simd_u32x8_*`, `simd_f32x8_*`), lowering to AVX2 / SSE2 / NEON or portable scalar depending on target CPU (`gamepkg build --optimized`):
  - `sha1.rs`: 4-lane SIMD SHA-1 ROM verification.
  - `video.rs`: 8-pixel-wide SIMD RGBA8 conversion (`0.010 ms/frame` at 1x, `0.011 ms/frame` at 2x, `0.139 ms/frame` at 3x, `0.167 ms/frame` at 4x) with vectorized `copy_within` scanline duplication.
  - `apu.rs`: 8-sample-wide SIMD stereo PCM16 mixing, DAC LUT, and cached stereo output.
  - `gb.rs`: Event-driven hardware clock synchronization (`next_event`), cached ROM/WRAM/SRAM/VRAM bank offsets, hot-path memory bus dispatch, and zero-allocation per-frame execution (`0.314 ms/frame`, `3,187 FPS` unthrottled on x86-64).
- **Battery Save Persistence**: In-game Pokemon Yellow saves written to MBC5 32 KiB SRAM are persisted atomically as `sram.sav` in the GamePKG private save grant via `file_replace`.
