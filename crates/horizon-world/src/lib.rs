//! Vanilla-compatible world data for Horizon. This crate does not run gameplay.
#![forbid(unsafe_code)]

/// LivingEntity effect tick loop, including native iterator failure handling.
pub mod active_effect_tick;
/// Living entity status storage and add/replace/remove lifecycle ordering.
pub mod active_effects;
/// Bind health calculations to registered entity attributes and mutable data.
pub mod attribute_health;
/// Live AttributeMap instance lookup and update/synchronization queue ownership.
pub mod attribute_map;
/// Consequences of LivingEntity attribute changes, preserving virtual call order.
pub mod attribute_updates;
/// Ordered attribute modifiers, native cache invalidation and permanent state.
pub mod attributes;
#[cfg(test)]
#[path = "../examples/support/bench_support.rs"]
pub(crate) mod bench_support;
/// Cached/dynamic no-context collision queries and explicit contextual block rules.
pub mod block_collision;
/// Lazy block collision selection in vanilla cursor/query order. Providers own
pub mod block_collision_scan;
/// Proto-chunk block-entity storage. Active payloads are caller-owned runtime
pub mod block_entities;
/// Block.pushEntitiesUp when replacement collision geometry adds occupied space.
pub mod block_entity_push;
/// Registered block landing/bounce reactions and their ordered world effects.
pub mod block_landing;
/// Block placement operations used by the simple-block world-generation feature.
pub mod block_placement;
/// Immutable block-definition flags and legacy solidity calculated from cached
pub mod block_properties;
/// Neighbor face visibility over immutable block definitions and occlusion grids.
pub mod block_render;
/// A block state's properties: a few name/value pairs, sorted by name, read
pub mod block_state_properties;
/// Native support tests over an already-selected block support shape. Selecting
pub mod block_support;
/// Initial block-survival rules over version-bound definitions and world queries.
pub mod block_survival;
/// Blocking-component durability dispatch bound to stored item durability.
pub mod blocking_item_damage;
/// Blocks-attacks scalar reduction, delay/cooldown and item-damage rules.
pub mod blocking_rules;
/// Bundle weight arithmetic and lazy caching. The checked integer operations
pub mod bundle_weight;
/// Moving-structure carriers. Slices of the moving structures design
pub mod carrier;
/// Saved section palettes and storage-level chunk access. Changes here do not
pub mod chunk;
/// Pinned generation-status identities and ordering. A status describes progress;
pub mod chunk_status;
/// Registered climbing tags and trapdoor/ladder support with entity state order.
pub mod climbing;
/// Version-pinned cached block collision data, without entity-context behavior.
pub mod collision;
/// Collision queries over a captured entity state. Entity lifecycle, mutable
pub mod collision_context;
/// Collision exclusions (arismoko/horizon#3717): boxes of an entity's own level in which that level's blocks do
pub mod collision_exclusions;
/// Native armor/toughness and enchantment-protection damage arithmetic.
pub mod combat_rules;
/// Durability backed by native-style component prototypes and patches.
pub mod component_durability;
/// Shared immutable prototypes with ordered, copy-on-write component patches.
pub mod component_patch;
/// Region codecs, including lz4-java's block framing (not the LZ4 frame format).
pub mod compression;
/// NeoForge's load conditions (`neoforge:conditions`): a data file that has
pub mod conditions;
/// Consumable component timing and ordered particle/sound emission.
pub mod consumable;
/// Concrete non-teleport consume effects. Actor status storage and sound
pub mod consume_effect;
/// Entity, living and player damage-immunity predicate ordering.
pub mod damage_immunity;
/// Living damage-source bypass, armor and resistance/protection dispatch.
pub mod damage_reduction;
/// Version-checked damage definitions/tags and ordinary source identity queries.
pub mod damage_source;
/// Vanilla's DataFixers (`net.minecraft.util.datafix`, DataVersion 99 on):
pub mod datafix;
/// The parts of vanilla's `DimensionType` Horizon reads, and the attributes keyed on the level today.
pub mod dimension_type;
/// Uncached support-shape selection. Block entities are queried through snapshots;
pub mod dynamic_support;
/// Player crouching edge backoff and its lazy collision-free probes.
pub mod edge_backoff;
/// MobEffect attribute templates and native modifier traversal/evaluation order.
pub mod effect_attribute_modifiers;
/// Base LivingEntity effect eligibility, attribute refresh and passenger updates.
pub mod effect_notifications;
/// Pinned registered MobEffect particle factories and native option identity.
pub mod effect_particles;
/// Living effect particle, invisibility and glowing synchronization.
pub mod effect_sync;
/// EntityGetter collision shape selection over an ordered entity snapshot.
pub mod entity_collision;
/// Entity fluid immersion trackers and current accumulation across update ticks.
pub mod entity_fluid;
/// Entity water-entry effects and current forces around immersion updates.
pub mod entity_fluid_tick;
/// Entity.move ordering around collision, support, landing and movement effects.
pub mod entity_move;
/// Entity obstruction against a voxel shape. Entity storage, lifecycle and
pub mod entity_obstruction;
/// Environment attributes (`net.minecraft.world.attribute`): the registry of attributes with
pub mod environment_attributes;
/// `EnvironmentAttributeSystem`: each attribute's value is its default run through a stack of
pub mod environment_system;
/// Timelines (`net.minecraft.world.timeline`): tracks of keyframes that change environment
pub mod environment_timeline;
/// Server-player delivery of extra items created by consuming an item.
pub mod extra_items;
/// Base Entity fall-distance accumulation and landing callback ordering.
pub mod fall_damage;
/// Fluid states carried by the pinned vanilla block-state registry.
pub mod fluid;
/// Entity fluid scan bounds and the boat passenger waterline restriction.
pub mod fluid_box;
/// Fluid definitions exported from the pinned game's registry, validated at load.
pub mod fluid_definitions;
/// Neighbor-derived water/lava currents and falling-fluid wall deflection.
pub mod fluid_flow;
/// Native section-ordered liquid occupancy over resident registered block states.
pub mod fluid_occupancy;
/// Persistent pinned-fluid collision/ray shapes, including first-query caching.
pub mod fluid_shape;
/// Hunger, saturation, exhaustion and server-side natural regeneration.
pub mod food;
/// Food component listener: consumption sounds, stored hunger and burp ordering.
pub mod food_properties;
/// FoodData fields in a vanilla player NBT compound.
pub mod food_storage;
/// Entity.isFree: offset collision clearance followed by resident liquid checks.
pub mod free_space;
/// Making a rename durable: the folder that holds the renamed file synced.
pub mod fs_sync;
/// Supporting-block selection and Entity ground-state transitions.
pub mod ground_support;
/// Packed column heights and the six Java 26.3 heightmap predicates.
pub mod heightmap;
/// Holder sets as data files write them, read by one decoder for every field
pub mod holder_set;
/// Complete registry-bound interaction shapes for ray-face overrides.
pub mod interaction_shapes;
/// ItemStack finish-use component effects over shared stack storage. The copy
pub mod item_after_use;
/// Living item-blocking dispatch around direction and component reductions.
pub mod item_blocking;
/// Item cooldown storage with native hash-map expiry order and callback prefixes.
pub mod item_cooldowns;
/// A shared snapshot of the item defaults loaded after registries freeze.
pub mod item_defaults;
/// Item-stack durability storage and mutation ordering. This is the durability
pub mod item_durability;
/// Eating particles retain one item template while reading live actor state.
pub mod item_particles;
/// Item-stack data kernels over component storage. Stable object identity belongs
pub mod item_stack_storage;
/// Immutable item templates and strict stack validation. Template component
pub mod item_template;
/// Living blocking-item eligibility retains the component's delay, but rereads
pub mod item_use;
/// Version-pinned registered item identities and the component projection used
pub mod item_use_catalog;
/// Living item-use lifecycle ordering over stable item-stack handles.
pub mod item_use_lifecycle;
/// Begin using a held stack, retaining native callback and flag ordering.
pub mod item_use_start;
/// Reading a prepared JSON file with the file named in the error.
pub mod json_file;
/// A data folder's files read from the disk once while a load holds them.
pub mod json_folder;
/// JSON data kept as its text and read into a `Value` the first time it is
pub mod lazy_json;
/// Server-side vanilla block behaviour: `Level.setBlock` with neighbour and
pub mod level;
/// Contextual water/lava collision selection. Fluid simulation and entity-specific
pub mod liquid_collision;
/// LivingEntity query/refresh dispatch over registered live attribute storage.
pub mod live_attribute_updates;
/// LivingEntity walking, climbing and airborne velocity integration.
pub mod living_air;
/// Inner living/player damage application after the outer hurt gates.
pub mod living_damage;
/// Living-entity fall damage calculation, impulse exemption and callback order.
pub mod living_fall;
/// LivingEntity water/lava travel and fluid escape/buoyancy velocity updates.
pub mod living_fluid;
/// Living health/absorption limits and healing/query dispatch order.
pub mod living_health;
/// Outer living damage dispatch, cooldown writes and post-hit service ordering.
pub mod living_hurt;
/// LivingEntity's fluid refresh and landing effects around base fall handling.
pub mod living_landing;
/// Default living jump, gravity, flight-speed and air-drag calculations.
pub mod living_motion;
/// Loot tables: `LootTable.fill` for chest-style loot tables (pools,
pub mod loot;
/// The gate one physical entity move goes through (arismoko/horizon#2414): what the move's
pub mod move_gate;
/// Movement distances, footsteps, swimming and flapping event dispatch.
pub mod movement_emission;
/// Registry-bound block movement coefficients, identities and reloadable tags.
pub mod movement_properties;
/// Native post-collision restitution, including lazy bounce queries and effects.
pub mod movement_restitution;
/// ServerPlayer.checkMovementStatistics. Called for accepted movement, separately
pub mod movement_statistics;
/// Support-dependent block positions and Entity movement factors.
pub mod movement_support;
/// Data-only inputs carried from an owning load boundary to native load hooks.
pub mod native_load_context;
/// Callbacks into the executable for data-loading native trait mods.
pub mod native_load_hooks;
/// Callbacks into the executable for hooks fired while a feature generates: on
pub mod native_worldgen_hooks;
/// Default fastutil object map with live indexed entries and native traversal.
pub mod object_open_map;
/// Default fastutil ObjectOpenHashSet storage and live iterator semantics.
pub mod object_open_set;
/// `ResourceFilterSection`: the `filter` section of a data pack's
pub mod pack_filter;
/// A small regular-expression subset for `pack.mcmeta` filter blocks (Java
pub mod pattern;
/// Per-tick Entity piston movement accumulation and displacement limiting.
pub mod piston_movement;
/// `PistonMovingBlockEntity.moveCollidedEntities`, `moveStuckEntities` and
pub mod piston_push;
/// Moving-piston collision selection and interpolation over immutable state IDs.
pub mod piston_shape;
/// Player-specific hunger guards and virtual/direct state access distinctions.
pub mod player_food;
/// Player absorption uses virtual synchronized-data access, unlike base living
pub mod player_health;
/// Player difficulty/ability gates and server PvP dispatch before living hurt.
pub mod player_hurt;
/// Player-specific swimming and ability-flight behavior around living travel.
pub mod player_travel;
/// Vanilla point-of-interest classification for saved block states, and the
pub mod poi;
/// Powder snow collision over entity metadata and lazily queried walkability.
pub mod powder_snow_collision;
/// Anvil region reading, export to a new region, and in-place chunk writes
pub mod region;
/// Runtime block-state IDs imported from a version-pinned registry data export.
pub mod registry;
/// Bind the native cursor to actual registry behavior and chunk providers.
pub mod registry_collision_scan;
/// Fall-reset rays bound to registered interactions, fluid states and live queries.
pub mod registry_fall_ray;
/// Registered fluid contents, flow tags and native block support composition.
pub mod registry_fluid;
/// Below-zero upgrade metadata and resident block transformations.
pub mod retrogen;
/// Server-player outer hurt composed with registered attributes and player storage.
pub mod server_player_combat;
/// Compose ordinary server-player inner damage with registered attributes,
pub mod server_player_damage;
/// `StringTagVisitor` (compact SNBT, `Tag.toString`) and Java's number
pub mod snbt_text;
/// Consume effects bound to an entity's shared active-effect storage.
pub mod stored_consume;
/// Effect modifier dispatch bound to a captured attribute map and its instances.
pub mod stored_effect_attributes;
/// Native suffocation predicates bound to a registry and a resolved block-tag set.
pub mod suffocation;
/// Entity swimming state transitions and the player's flying-ability guard.
pub mod swimming;
/// Synchronized float storage using boxed Java Float equality.
pub mod synced_floats;
/// One tag's files over the resource stack, folded as NeoForge 26.3's
pub mod tag_layers;
/// Random teleport consumable: candidate draws, bounds and success effects.
pub mod teleport_consume;
#[cfg(test)]
mod test_log;
#[cfg(test)]
pub(crate) mod test_prepared;
/// Save-format bridge for scheduled block/fluid ticks. Registry identity is
pub mod tick_data;
/// Use-remainder conversion preserves stack identity and only creates a
pub mod use_remainder;
/// Native float-table view direction and horizontal blocking angle arithmetic.
pub mod view_direction;
/// Water-entry sound, particles and game event, with native random draw order.
pub mod water_splash;
/// Entity.collide collection order and step resolution over a collision world.
pub mod world_movement;
/// BlockGetter clipping: ordered block/fluid queries and interaction-face override.
pub mod world_ray;
/// Version-specific noise, density registry and terrain-router JSON decoding.
pub mod worldgen;

/// The Minecraft data version this crate targets.
pub const DATA_VERSION: i32 = horizon_core::version::DATA_VERSION;

/// Shared stack identity for inventories. Cloning a reference retains the same
pub mod item_stack_refs;
/// SimpleContainer storage and transfers using shared stack references.
pub mod simple_container;

/// Player inventory storage and selection. Equipment is shared with its entity;
pub mod player_inventory;

/// Player inventory resource insertion. The source stack is consumed in place;
pub mod inventory_pickup;

/// Inventory/equipment ticking composed with ItemStack's pop-time update and
pub mod inventory_tick;

/// Player hand access through the selected inventory slot and shared equipment.
pub mod player_equipment;

/// Pinned living-entity use flags backed by synchronized byte storage.
pub mod living_use_flags;
/// Shared status-effect instances. Cloning retains identity; copy_instance
pub mod status_effect;
/// How a client moves a living entity it doesn't simulate along the
pub mod stepped_interpolation;
/// Synchronized typed values with native callback/dirty ordering.
pub mod synced_values;

/// Living item-use lifecycle bound to player inventory, shared stack identity
pub mod inventory_use;
