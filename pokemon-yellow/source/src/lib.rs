// Native-services entry point for the statically compiled 100% Rust port of
// Pokemon Yellow Version (UE) [C][!] on GamePKG 0.4.x.
// GamePKG injects the audited `mod gamepkg` compatibility layer at build time.

pub mod apu;
pub mod gb;
pub mod input;
pub mod native;
pub mod overlay;
pub mod ppu;
pub mod recomp;
pub mod rom;
pub mod runtime;
pub mod sha1;
pub mod video;

pub fn game_main() {
    runtime::game_main();
}
