//! `cargo horizon-mod`: the subcommand library for making Horizon content mods
//! (`docs/modpacks.md`). The binary (`src/main.rs`) drives `new`, `update`, `internals`, `build`
//! and the rest over the modules here (`bounded`, `check`, `internals`, `jar`, `layouts`,
//! `registry`, `sdk_fetch`, `uses_table`, `wasm`); this library target exists so those modules and
//! their tests compile and document as one unit. See `src/main.rs` for the full command reference.
