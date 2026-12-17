# GB — PokemonYellow

GamePKG port maintained by Centrexity. Package recipe: [pokemon-yellow/](pokemon-yellow/).
Package ID: `com.gamepkg.pokemon-yellow`. Credits, upstream attribution and licenses remain
in the package directory.

## Overview

A **100% Rust, statically compiled, zero-emulation** port of **Pokemon Yellow Version (UE) [C][!]**
(Game Boy Color enhanced) targeting GamePKG 0.4.x native services (`game_main`).

- **Zero Cargo dependencies** in [pokemon-yellow/source/](pokemon-yellow/source/); uses only `std`
  plus the audited [GamePKG service SDK](https://github.com/centrexity/GamePKG/blob/main/docs/PORT_SERVICES.md).
- **True static recompilation**: All executable SM83 banks are statically compiled offline into
  native Rust modules under `pokemon-yellow/source/src/recomp/`. No SM83 opcode fetch or
  interpreter loop runs at runtime.
- **100% accurate Game Boy Color hardware runtime**: Full CGB color palettes, scanline PPU,
  T-cycle-accurate 4-channel APU including authentic Pikachu 1-bit PCM voice clips, MBC5 mapper,
  and atomic 32 KiB battery SRAM persistence.
- **SIMD & generic optimizations**: Uses GamePKG's compile-time SIMD helpers (`simd_u32x4_*`,
  `simd_u32x8_*`, `simd_f32x8_*`) for SHA-1 verification, 1x–4x internal resolution RGBA8 scaling,
  and 48 kHz stereo audio mixing.
- **Controls, hotkeys & launch options**: See [POKEMON_YELLOW.md](POKEMON_YELLOW.md) for full
  details (`--render-scale 1..4`, independently resizable window, backtick `` ` `` stats overlay,
  `Alt+Enter` fullscreen, `Alt+F4` clean exit, keyboard and gamepad support).
- **Development harness & tests**: Live separately under [dev/](dev/) so `pokemon-yellow/source/`
  remains pure for GamePKG source scanning and isolated native compilation.

## Build and services

Use the GamePKG app to verify, build and launch signed packages. Maintainers can pack and build
`pokemon-yellow/` with:

```sh
gamepkg pack pokemon-yellow --key /path/to/creator.key -o /tmp/pokemon-yellow.gamepkg
gamepkg verify /tmp/pokemon-yellow.gamepkg
gamepkg install /tmp/pokemon-yellow.gamepkg --trust-creator
gamepkg build com.gamepkg.pokemon-yellow --optimized
gamepkg run com.gamepkg.pokemon-yellow --rom "Pokemon - Yellow Version (UE) [C][!].gbc" --render-scale 2
```

Use the established publisher key identified in `creator-identity.json` for official releases;
do not generate a replacement identity for releases. Supply your own clean original Pokemon Yellow
(UE) [C][!] ROM; ROMs, saves, private verification data, and credentials are never included.

## Catalog and releases

The shared catalog and historical pre-split history remain in
[GamePKG_Ports](https://github.com/centrexity/GamePKG_Ports). Existing manifest update URLs and
package identity are preserved.
