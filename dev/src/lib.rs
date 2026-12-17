#![allow(dead_code, unused_imports)]

pub mod gamepkg;

#[path = "../../pokemon-yellow/source/src/apu.rs"]
pub mod apu;
#[path = "../../pokemon-yellow/source/src/gb.rs"]
pub mod gb;
#[path = "../../pokemon-yellow/source/src/input.rs"]
pub mod input;
#[path = "../../pokemon-yellow/source/src/native.rs"]
pub mod native;
#[path = "../../pokemon-yellow/source/src/overlay.rs"]
pub mod overlay;
#[path = "../../pokemon-yellow/source/src/ppu.rs"]
pub mod ppu;
#[path = "../../pokemon-yellow/source/src/recomp/mod.rs"]
pub mod recomp;
#[path = "../../pokemon-yellow/source/src/rom.rs"]
pub mod rom;
#[path = "../../pokemon-yellow/source/src/runtime.rs"]
pub mod runtime;
#[path = "../../pokemon-yellow/source/src/sha1.rs"]
pub mod sha1;
#[path = "../../pokemon-yellow/source/src/video.rs"]
pub mod video;

#[cfg(test)]
mod tests;
