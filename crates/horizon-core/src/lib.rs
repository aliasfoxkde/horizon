//! Horizon's initial simulation primitives, targeting the Minecraft Java Edition version in [`version`].
//!
//! This is not a playable game. Differential checks cover only the operations
//! listed in docs/rust-parity.md; the rest of vanilla remains unimplemented.
#![forbid(unsafe_code)]

/// How a humanoid model poses an arm, and the names item declarations give them.
pub mod arm_pose;
/// The cache files a start writes on threads of their own.
pub mod background_writes;
/// Block-to-quart biome lookup for Java Edition 26.3.
pub mod biome;
/// Inclusive integer boxes.
pub mod bounding_box;
/// Packed carving masks and vanilla's ordered inclusive column segments.
pub mod carving;
/// Java 25 character names for SNBT named escapes.
pub mod character_names;
/// What a mod lays over each chunk the generator finishes.
pub mod chunk_shape;
/// Shared vanilla colour calculations.
pub mod color;
/// Redstone connection shapes.
pub mod connection_kind;
/// Compiled density samplers for Java Edition 26.3.
pub mod density;
/// Dimension types.
pub mod dimension;
/// Where equipment is worn.
pub mod equipment_slot;
/// A fast, non-cryptographic hasher for hot maps keyed by small integers.
pub mod fast_hash;
/// The game modes shared by command parsing, gameplay and the mod API.
pub mod game_mode;
/// Double-precision simulation geometry for the pinned Java Edition target.
pub mod geometry;
/// Validated resource identifiers, with Java hashing and path-first ordering.
pub mod identifier;
/// Java 25 (Unicode 16) operations on one UTF-16 code unit.
pub mod java_character;
/// A hash map with Java's iteration order.
pub mod java_hash_map;
/// Java's floating-point spelling, shared by SNBT and JSON numeric conversions.
pub mod java_number;
/// `java.lang.Math` as HotSpot computes it on the machine Horizon runs on.
pub mod jmath;
/// Iterative JSON/NBT conversion, following 26.3 JsonOps and NbtOps.
pub mod json_nbt;
/// Resource identifiers that can safely name a world's level folders.
pub mod level_id;
/// A level's key (`ResourceKey<Level>`), interned by id.
pub mod level_key;
/// A level's name as a player holds it, interned to a shared small id.
pub mod level_name;
/// Java Edition NBT with lossless UTF-16 strings and 26.3 mixed-list wrappers.
pub mod nbt;
/// Neighbour update flags.
pub mod neighbour_update;
/// The "No AI" switch that turns off every AI feature of Horizon.
pub mod no_ai;
/// Opening files for writing without following a symbolic link at their name.
pub mod no_follow;
/// Base noise samplers for the pinned 26.3 target.
pub mod noise;
/// The resident `PalettedContainer` of Java Edition 26.3.
pub mod paletted;
/// Integer coordinates and vanilla's packed position formats.
pub mod position;
/// `horizon-data.bin`: the prepared folder's small files in one file.
pub mod prepared_files;
/// Portable item provenance vocabulary and the opt-in disk codec scope.
pub mod provenance;
/// Vanilla's two seeded random streams.
pub mod random;
/// Release and version channels.
pub mod release;
/// Palette indices packed into padded 64-bit words.
pub mod storage;
/// Java text conversions shared by registry and client resource binding.
pub mod text;
/// Scheduled block/fluid tick machinery for Java Edition 26.3.
pub mod ticks;
/// Pure trading arithmetic shared by engine offers and API snapshots.
pub mod trading;
/// Item use animations.
pub mod use_animation;
/// What Minecraft 26.3 states about itself.
pub mod version;

pub use level_key::LevelKey;
pub use level_name::LevelName;
pub use version::VANILLA_VERSION;

/// Queried loot table id before a root roll finishes, or for an unnamed root.
pub const UNKNOWN_LOOT_TABLE: &str = "neoforge:unknown_loot_table";
