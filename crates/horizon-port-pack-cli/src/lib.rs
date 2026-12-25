//! `horizon-port-pack`: the command-line front end for porting a Java modpack to Horizon
//! (`docs/modpacks.md`). The binary (`src/main.rs`) drives the `import`, `inventory`, `fetch`,
//! `carry`, `report`, `check`, `port`, `upgrade-datapack` and `events` subcommands over the
//! `horizon-port-pack` library; this library target exists so the crate's modules and their tests
//! compile and document as one unit. See `src/main.rs` for the full command reference.
