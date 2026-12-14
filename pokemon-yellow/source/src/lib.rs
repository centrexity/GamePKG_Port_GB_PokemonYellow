// Native-services entry point for the dependency-free Rust port of gen1recomp.
// GamePKG stages the audited service client as `mod gamepkg` before compiling.

mod cache;
mod engine;
mod extract;
mod fixed_step;
mod image;
mod input;
mod json;
mod json_build;
mod lua_writer;
mod manifest_data;
mod native;
mod png;
mod rom;
mod sha1;
mod video;

pub fn game_main() {
    let mut machine = crate::engine::Engine::new();
    machine.run();
}
