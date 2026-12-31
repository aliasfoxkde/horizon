//! The client's world data, rendering and screens: chunks, meshing, light, streaming, the renderer,
//! the HUD, menus and settings. Gameplay (horizon-client) builds on it; nothing here reaches gameplay.
#![forbid(unsafe_code)]

#[cfg(not(target_arch = "wasm32"))]
pub use std::time::Instant;
/// The frame timers' instant: `web_time` on wasm (the client passes
/// `web_time::Instant` there, winit's clock), `std` elsewhere.
#[cfg(target_arch = "wasm32")]
pub use web_time::Instant;
/// Android gamepad input, adapted from Starling.
pub mod android_gamepad;
/// Android runtime hooks, adapted from Starling.
pub mod android_runtime;
/// Block and render assets.
pub mod assets;
/// Atlas sprite sources: the `atlases/*.json` definitions listing an atlas's sprites.
pub mod atlas_sources;
/// Sound playback: vanilla's SoundEngine bookkeeping over a small mixer.
pub mod audio;
/// The Microsoft account the launcher signed in, from its session file.
pub mod auth;
/// GPU Culling's Auto mode: the setting switched by what limits the frame.
pub mod autotune;
/// The ban notices queued before the title screen.
pub mod ban_notice;
mod better_grass;
/// Right-to-left text reordering behind `Language.getVisualOrder`.
pub mod bidi;
/// Biome colours from the pinned biome definitions and colormaps.
pub mod biome;
/// Bulk block edits written straight into the resident sections.
pub mod block_edit;
/// The world's block entities and the order they tick in.
pub mod block_entities;
/// Client-ticked block-entity animation state, as vanilla's block entities keep it.
pub mod block_entity_anim;
/// OptiFine custom entity models over the block entities' models.
pub mod block_entity_cem;
/// Block-entity renderers: chests, shulker boxes, signs and friends.
pub mod block_entity_render;
/// Where a block's textures are in the block sprite arrays.
pub mod block_sprites;
/// Every block state's facts and looks by its id.
pub mod block_states;
/// The world border wall renderer and its state.
pub mod border_render;
/// Breaking quads and SheetedDecalTextureGenerator UVs.
pub mod breaking;
/// Potions and the brewing stand registries.
pub mod brewing;
/// Camera matrices and the joml rotation helpers the renderer shares.
pub mod camera;
/// World cells and carriers locked while a carrier ownership operation runs.
pub mod carrier_fences;
/// Chat: the message list with wrapping, history, fading and scrolling.
pub mod chat;
/// Resident client chunk storage with reference-counted sections.
pub mod chunk;
/// Resident chunk membership, with a token for consumers that cache its keys.
pub mod chunk_map;
/// OptiFine's Custom Item Textures rules from the enabled packs.
pub mod cit;
/// Custom Item Textures for worn armour and elytra.
pub mod cit_armor;
/// The ids Custom Item Textures' files take in Horizon's atlas and model library.
pub mod cit_assets;
/// Custom Item Textures' enchantment glints.
pub mod cit_glint;
/// The files of the resources the game loaded, packs over vanilla's.
pub mod client_resources;
/// Cloud visibility and flat/fancy cell geometry.
pub mod clouds;
/// Collision queries against the resident chunks used by the renderer.
pub mod collisions;
/// CommandBlockEntity with its BaseCommandBlock state.
pub mod command_block;
/// OptiFine connected textures (`optifine/ctm`) at mesh time.
pub mod connected;
/// Container block entities: chests, barrels and the furnace kinds.
pub mod containers;
/// Horizon's controller settings screen, on the settings shell.
pub mod controller_ui;
/// Resource packs' core shaders (`shaders/core/*.vsh` and `.fsh`).
pub mod core_shader;
/// Crash reports laid out like vanilla's CrashReport.getFriendlyReport.
pub mod crash;
/// Custom sky layers a pack draws over the vanilla sky.
pub mod custom_sky;
/// Data packs and the parts of them commands use.
pub mod datapack;
/// Horizon Extras' dynamic lights from held light sources.
pub mod dynamic_light;
/// Dynamic Resolution: the resolution scale follows the GPU's frame time.
pub mod dynamic_resolution;
/// Player status effects, with hidden effects kept out of the HUD.
pub mod effects;
/// A dimension's environment attributes.
pub mod environment;
/// Horizon's optional extras: their settings.
pub mod extras;
pub(crate) mod extras_ui;
/// The Fx hasher for hot maps keyed by small integers.
pub mod fast_hash;
/// Fluid models drawn as boxes.
pub mod fluid_render;
/// FogRenderer and its fog environments.
pub mod fog;
/// Fonts (FontManager / FontSet) for text components.
pub mod font;
/// Fusion connected textures at mesh time.
pub mod fusion;
/// GPU renderer: terrain, sky, block outline and HUD.
pub mod gfx;
/// Horizon's own graphics settings beyond vanilla's options.
pub mod graphics;
/// The look of Horizon's graphics settings screen.
pub mod graphics_style;
/// Horizon's graphics settings screen: every video setting on one list.
pub mod graphics_ui;
/// HDR calibration, full screen, one step at a time.
pub mod hdr_calibration;
/// 2D overlay: one atlas holding GUI sprites, the bitmap font and text batches.
pub mod hud;
/// The HUD kit: small immediate-mode pieces Horizon's overlays share.
pub mod hud_kit;
/// Layout of vanilla's Hud as draw calls.
pub mod hud_layout;
/// The Hud overlays laid out as GuiDraw calls.
pub mod hud_overlays;
/// EffectsInInventory: active effect panels beside the inventories.
pub mod inventory_effects;
/// Gson's HTML-safe string escaping and lenient JSON reader.
pub mod java_text;
mod jei_sprites;
/// JigsawBlockEntity: name, target, pool, joint and priorities.
pub mod jigsaw_block;
/// Android on-screen keypad, adapted from Starling.
pub mod keypad;
/// Native terrain-sheet models with explicit material and UV policy.
pub mod terrain_model;
pub use horizon_polytone::creative_tabs as polytone_creative_tabs;
pub use horizon_world::json_folder;
/// Load-time dimension-key resolution and loading presentations.
pub mod dimension_transition;
/// What each mod's world fluid draws with in the world.
pub mod fluid_models;
#[cfg(test)]
mod lang_key_tests;
/// LevelLoadingScreen: "Loading terrain..." over the chunk status map.
pub mod level_loading;
/// Sky and block light for one chunk, flood-filled over its neighbourhood.
pub mod light;
/// Bounded voxel-column terrain beyond the resident chunk area.
pub mod lod;
/// The game's log, as vanilla's log4j configuration writes it.
pub mod logging;
/// Horizon's mark on the text grid, for an inline text sprite.
pub mod mark_sprite;
/// Vanilla's menu background blur post chain.
pub mod menu_blur;
/// The look of the screens vanilla doesn't have that the engine draws.
pub mod menu_style;
/// Section meshing on worker threads.
pub mod mesher;
/// The minimap extra: a 16x16 tile per loaded chunk.
pub mod minimap;
/// MipmapGenerator: the mip levels of a sprite.
pub mod mipmap;
/// Keyframe animations mods and packs ship.
pub mod mod_animations;
/// The block-state definition types native mods register.
pub mod mod_block_state_models;
/// What Options > Mods > Browse mods shows.
pub mod mod_browser;
/// The chunk tickets native mods hold through their ticket controllers.
pub mod mod_chunk_tickets;
/// Installed mod state shared with launcher preparation.
pub mod mod_list;
/// The model loaders native mods register.
pub mod mod_model_loaders;
/// Render pipelines mods register.
pub mod mod_pipelines;
/// The atlas sprite source types native mods register.
pub mod mod_sprite_sources;
/// Parsed resource models for one startup or resource-pack reload.
pub mod model_library;
/// A blockstate-driven inspection gallery, separate from gameplay simulation.
pub mod models;
/// The Mods screen: a searchable, sortable list of the installed mods.
pub mod mods_screen;
/// The screen a window is on.
pub mod monitor;
/// MultiLineEditBox over MultilineTextField.
pub mod multiline_edit;
/// Texture-matched overlays drawn full bright over their base texture.
pub mod native_emissive;
/// options.txt exactly as Options.load/Options.save handle it.
pub mod options_file;
/// The OPTIONS data fixers of 26.3 applied to raw key/value strings.
pub mod options_fixes;
/// The options screens: OptionsScreen, Video Settings and friends.
pub mod options_ui;
/// OverlayTexture: the hurt red and white flash.
pub mod overlay;
/// Browsing Modrinth for resource packs from the Select Resource Packs screen.
pub mod pack_browser;
/// The resource pack formats vanilla doesn't read, on the engine's extension point.
pub mod pack_formats;
/// The engine's extension points for resource pack formats vanilla doesn't read.
pub mod pack_hooks;
/// The Pack Options screen, on the settings shell.
pub mod pack_options_ui;
/// The colours a pack replaces where vanilla hardcodes them.
pub mod pack_palette;
/// The resource pack screen (PackSelectionScreen).
pub mod pack_screen;
/// Tags as resource packs' files name them.
pub mod pack_tags;
/// Resource pack discovery in the resourcepacks folder.
pub mod packs;
/// The controller's menu cursor in inventories.
pub mod pad_cursor;
/// A controller button as the player sees it.
pub mod pad_glyph;
/// The shared atlas's LabPBR maps for shader packs.
pub mod paged_maps;
/// Loading many small files at once with a contented pool.
pub mod par;
/// Client particle engine and the vanilla particle types.
pub mod particles;
#[cfg(target_os = "linux")]
/// A stopped sampler session as the capture's samples message.
pub mod perf_capture;
/// The GPU pass timers' readings as the capture's gpu messages.
pub mod perf_gpu;
/// The points of interest of each resident section.
pub mod poi_sections;
/// Resource packs' Polytone post chains.
pub mod polytone_post;
/// Vanilla's post-effect chains.
pub mod post_chain;
/// Vanilla's post-processing GLSL.
pub mod post_glsl;
/// PotentSulfurBlockEntity's reads of the level.
pub mod potent_sulfur;
/// Input method composition text.
pub mod preedit;
/// Vanilla's context_int_provider and context_float_provider values.
pub mod providers;
/// PvP and HUD options.
pub mod pvp;
/// The PvP & HUD page's HUD widgets.
pub mod pvp_hud;
/// The screen effect spectating an entity puts on.
pub mod spectator_shaders;
pub use horizon_assets::resource_source;
/// Borrowed adapters for load and loop hooks shared by client-lib and gameplay.
pub mod api_context;
/// The radial menu's pages in the controller settings.
pub mod radial_editor;
/// The radial menu over play.
pub mod radial_overlay;
/// The randoms vanilla creates unseeded.
pub mod random_source;
/// authlib's abuse-reporting service without its screens.
pub mod report;
/// Menu screens as the GuiGraphicsExtractor calls vanilla's widgets make.
pub mod screen_draw;
/// Full-screen camera effects drawn between the world and the HUD.
pub mod screen_effects;
/// Game events and the vibration system shared by sculk sensors.
pub mod sculk;
/// Sets of section indexes in a chunk column, a bit per section.
pub mod section_mask;
/// Far terrain on servers: each sent chunk kept as its far-terrain summary.
pub mod server_terrain;
/// Player settings persisted in options.txt with vanilla's keys.
pub mod settings;
/// What Horizon's searchable settings screens share.
pub mod settings_shell;
/// The Shader Options page of a `shaders/` pack.
pub mod shader_options;
/// The shader packs in the shaderpacks folder.
pub mod shader_pack_list;
/// Horizon's shader settings screen, on the settings shell.
pub mod shader_ui;
/// Sign block entities: two four-line text sides.
pub mod signs;
/// Player skins from profile textures properties.
pub mod skins;
/// Vanilla's friends machinery without its screens.
pub mod social;
/// Vanilla's SoundEngine bookkeeping, separated from the mixer.
pub mod sound_engine;
/// sounds.json sound events as vanilla's SoundManager.Preparations builds them.
pub mod sound_events;
/// SoundPreviewHandler: the sound a category volume slider plays.
pub mod sound_preview;
/// Named timings (wall and thread CPU) of a frame or tick.
pub mod spans;
/// Splitscreen's layout, pure data tested without a window.
pub mod split_layout;
/// Project a draft arrangement onto the Setup screen.
pub mod split_map;
/// Splitscreen's profile page.
pub mod split_profiles;
/// Setup's monitor map and draft window choices.
pub mod split_ui;
mod sprite_cache;
/// Shared nearest-sampled sprite array for block and item textures.
pub mod sprites;
/// Horizon's polar spyglass look.
pub mod spyglass_polar_look;
/// Chunk streaming: a worker pool generates, lights and meshes chunk columns.
pub mod streaming;
/// StructureBlockEntity: name, offset, size, mode and options.
pub mod structure_block;
/// Replay Studio Browser and Saved Recordings UI.
pub mod studio_ui;
/// The player list shown while the player-list key is held.
pub mod tab_list;
/// TestBlockEntity: mode, message and powered flag.
pub mod test_block;
/// TestInstanceBlockEntity: test, size, rotation and status.
pub mod test_instance_block;
/// Simple rolling terrain used until the vanilla overworld generator is bound.
pub mod testgen;
/// Temporal Frame Reprojection: alternate real and synthetic world frames.
pub mod tfr;
/// "RUST EDITION" under the classic title screen's logo.
pub mod title_edition;
/// Android touch controls, adapted from Starling.
pub mod touch;
/// Armour trims on worn armour.
pub mod trims;
/// Shared GUI widgets drawn as HUD quads.
pub mod ui;
/// The vault block entity and its data.
pub mod vault;
/// Rain and snow columns around the camera.
pub mod weather;
/// The labelled widgets and focus targets drawn in the last frame.
pub mod widgets;
/// Resident client world: streamed chunk columns plus game-loop bookkeeping.
pub mod world;
/// The world border extent geometry.
pub mod worldborder;
#[cfg(not(target_arch = "wasm32"))]
pub use horizon_assets::zip;
pub use horizon_client_core::Result;
pub use horizon_client_core::block_entity_nbt;
pub use horizon_client_core::block_entity_types;
pub use horizon_client_core::bossbar;
pub use horizon_client_core::component;
pub use horizon_client_core::fastutil_order;
pub use horizon_client_core::gamerules;
pub use horizon_client_core::lang;
pub use horizon_client_core::nbt_path;
pub use horizon_client_core::scoreboard;
pub use horizon_client_core::snbt;
pub use horizon_client_core::text;
pub use horizon_client_input::clipboard;
pub use horizon_client_input::gamepad;
pub use horizon_client_input::input;
pub use horizon_client_input::interaction_input;
pub use horizon_client_input::key_names;
pub use horizon_client_input::keybinds;
pub use horizon_client_input::keymapping;
pub use horizon_client_input::mouse;
pub use horizon_client_input::radial;
pub use horizon_client_input::window;
pub use horizon_command as command;
pub use horizon_items::blocks;
pub use horizon_items::bundle;
pub use horizon_items::cooldowns;
pub use horizon_items::enchant;
pub use horizon_items::item_data;
pub use horizon_items::items;
pub use horizon_items::random_sequences;

/// Vertex types and geometry packing.
pub mod render_geometry;
/// Engine-owned frame data and load-time render dispatch slots.
pub mod render_slots;

/// Extra world views a mod may draw.
pub mod render_views;

#[cfg(test)]
mod test_log;
