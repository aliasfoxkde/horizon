//! `horizon-bots`: load-test bots for any Minecraft Java Edition 26.3 server, vanilla, Paper or Horizon
//! (docs/server.md, section 9). Each bot logs in offline, goes through configuration as vanilla's client
//! does, answers keep-alives and pings, accepts teleports, acknowledges chunk batches, and moves at 20 Hz.
//!
//! Bots fly a little above the ground, so the server must give them creative mode (`gamemode=creative`
//! and `force-gamemode=true`): they need no world of their own, and no server can refuse their moves for
//! walking into terrain. Every behaviour is deterministic from `--seed`.
//!
//! The binary (`src/main.rs`) drives the behaviours; this library target exists so the crate's modules
//! (`build`, `far`, `survive`) and their tests compile and document as one unit. See `src/main.rs` for
//! the full command-line reference.
