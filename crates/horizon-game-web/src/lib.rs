//! The game as a browser loads it: one wasm module that starts the client.
//!
//! Built for `wasm32-unknown-unknown` and post-processed by `wasm-bindgen`.
//! The browser's event loop drives the same winit application the desktop runs;
//! `EventLoop::run_app` never returns there (winit throws to unwind the Rust
//! stack), so the start hook ends in the browser's own loop.

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(message: &str);
}

/// Starts the game once the module is instantiated.
#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
    log("horizon: start, entering main");
    horizon_game::main();
    log("horizon: main returned");
}
