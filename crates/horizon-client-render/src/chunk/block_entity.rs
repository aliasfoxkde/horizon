//! Block entity data: what a chunk stores for its block entities (`BlockEntity`
//! and its payloads). Plain data, as vanilla's block entities are world data;
//! their behaviour lives with the features that use them (`containers`,
//! `brewing`, `signs`, ...), which re-export these types under their old paths.
use horizon_client_core::{
    text::Text,
    who::{EventSource, Who},
};
use horizon_items::{banner_layer::BannerLayer, items::ItemStack};
mod mod_models;
pub use mod_api::item::containers::{ModContainer, ModEnergyBuffer, ModFluidTanks};
pub use mod_models::{ModBlockEntity, ModBlockEntityFields, ModRevision};
use std::{collections::HashMap, sync::Arc};
use {
    horizon_core::nbt::{Compound, Tag},
    horizon_world::level::sculk::SculkSpreader,
};

/// An entity's UUID as its four ints (`UUIDUtil.CODEC`).
pub type Uuid = [i32; 4];

/// The furnace block: plain, blast furnace or smoker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FurnaceKind {
    /// A furnace.
    Furnace,
    /// A blast furnace.
    BlastFurnace,
    /// A smoker.
    Smoker,
}
/// `AbstractFurnaceBlockEntity`: its slots, burning and cooking state.
#[derive(Clone, Debug)]
pub struct Furnace {
    /// Which furnace block this is.
    pub kind: FurnaceKind,
    /// Input, fuel and result.
    pub items: [Option<ItemStack>; 3],
    /// Ticks the fuel left burns.
    pub lit_remaining: i32,
    /// Ticks the current fuel lasts.
    pub lit_total: i32,
    /// Ticks the current recipe has cooked.
    pub cooking_timer: i32,
    /// Ticks the current recipe takes.
    pub cooking_total: i32,
    /// Cooking speed, from the block.
    pub speed: f32,
    /// `AbstractFurnaceBlockEntity.recipesUsed`: how many of each recipe this furnace has
    /// made since a player last took from its output. The experience is owed per recipe
    /// rather than per item, and a save keeps it as the `RecipesUsed` compound.
    pub recipes_used: HashMap<String, u32>,
}
#[derive(Clone, Debug)]
/// A block entity's data.
pub enum BlockEntity {
    /// `ChestBlockEntity`: its 27 slots.
    Chest(Vec<Option<ItemStack>>),
    /// A furnace, blast furnace or smoker.
    Furnace(Furnace),
    /// A brewing stand.
    Brewing(Box<BrewingStand>),
    /// Signs and hanging signs (`SignBlockEntity`).
    Sign(SignData),
    /// `JukeboxBlockEntity`: the record and its `JukeboxSongPlayer`.
    Jukebox(Jukebox),
    /// `BeaconBlockEntity`.
    Beacon(Box<Beacon>),
    /// `LecternBlockEntity`: the book and the open page.
    Lectern(Lectern),
    /// Sculk sensors, shriekers and catalysts (`crate::sculk`).
    Sculk(Box<SculkEntity>),
    /// `CreakingHeartBlockEntity`: its protector and the hurt emitter.
    CreakingHeart(Box<CreakingHeart>),
    /// `BannerBlockEntity`: the pattern layers.
    Banner(Banner),
    /// `CopperGolemStatueBlockEntity`: its own components, which hold the
    /// custom name of the golem it was (`createStatue`).
    CopperGolemStatue(Compound),
    /// `CrafterBlockEntity`.
    Crafter(Crafter),
    /// `SpawnerBlockEntity` (`crate::mobs::spawner`).
    Spawner(Box<Spawner>),
    /// `TrialSpawnerBlockEntity` (`crate::mobs::trial_spawner`).
    TrialSpawner(Box<TrialSpawner>),
    /// `VaultBlockEntity` (`crate::vault`).
    Vault(Box<Vault>),
    /// `BeehiveBlockEntity` of beehives and bee nests (`crate::beehive`).
    Beehive(Box<Beehive>),
    /// `CommandBlockEntity` of the three command blocks (`crate::command_block`).
    CommandBlock(Box<CommandBlock>),
    /// `CampfireBlockEntity` of campfires and soul campfires.
    Campfire(Box<Campfire>),
    /// `SkullBlockEntity` of every skull and head block.
    Skull(Skull),
    /// `TheEndGatewayBlockEntity`: its age and configured destination.
    EndGateway(EndGateway),
    /// `TheEndPortalBlockEntity`: no data, only identity.
    EndPortal,
    /// `DaylightDetectorBlockEntity`: no data, only the ticker
    /// (`DaylightDetectorBlock.tickEntity`).
    DaylightDetector,
    /// `BellBlockEntity`: saved identity only; ringing state is kept separately.
    Bell,
    /// `ConduitBlockEntity`: the UUID of its `destroyTarget` (`Target`). Its
    /// shape and animation are kept separately (`block_entity_anim`).
    Conduit(Option<[i32; 4]>),
    /// `EnchantingTableBlockEntity`: its custom name is the world's block name.
    EnchantingTable,
    /// Suspicious sand and gravel: saved loot and the transient brushed face.
    Brushable(Box<Brushable>),
    /// A shelf holds three displayed item stacks.
    Shelf(Box<Shelf>),
    /// `ChiseledBookShelfBlockEntity`: a `Container` of six one-book slots.
    ChiseledBookshelf(Box<ChiseledBookshelf>),
    /// A block entity of a mod (`native_block_entity`), kept as its saved
    /// compound for the mod to read and change.
    Mod(Box<ModBlockEntity>),
    /// `PotentSulfurBlockEntity` (`game/blocks/potent_sulfur.rs`).
    PotentSulfur(PotentSulfur),
    /// `StructureBlockEntity` (`structure_block.rs`).
    StructureBlock(Box<crate::structure_block::StructureBlock>),
    /// `JigsawBlockEntity` (`jigsaw_block.rs`).
    JigsawBlock(Box<crate::jigsaw_block::JigsawBlock>),
    /// `TestBlockEntity` (`test_block.rs`).
    TestBlock(Box<crate::test_block::TestBlock>),
    /// `TestInstanceBlockEntity` (`test_instance_block.rs`).
    TestInstanceBlock(Box<crate::test_instance_block::TestInstanceBlock>),
}
/// The vanilla menus a mod container can open, with the slot count each
/// shows: slot grids, and the furnaces' (input, fuel, result), whose four
/// data slots draw the flame (`data[0]` of `data[1]`) and the arrow
/// (`data[2]` of `data[3]`), as `AbstractFurnaceBlockEntity.dataAccess`.
pub const MOD_MENUS: [(&str, usize); 11] = [
    ("minecraft:furnace", 3),
    ("minecraft:blast_furnace", 3),
    ("minecraft:smoker", 3),
    ("minecraft:hopper", 5),
    ("minecraft:generic_3x3", 9),
    ("minecraft:generic_9x1", 9),
    ("minecraft:generic_9x2", 18),
    ("minecraft:generic_9x3", 27),
    ("minecraft:generic_9x4", 36),
    ("minecraft:generic_9x5", 45),
    ("minecraft:generic_9x6", 54),
];
/// `PotentSulfurBlockEntity`: the seconds left to the geyser's next change of
/// state (`waitingCountdown`, saved as `countdown`) and the game time of its
/// last eruption block event, which the client's plume counts from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PotentSulfur {
    /// Seconds left to the next change of state; -1 for none.
    pub waiting_countdown: i32,
    /// Game time of the last eruption, which the plume counts from.
    pub eruption_tick: i64,
}
impl Default for PotentSulfur {
    fn default() -> Self {
        Self {
            waiting_countdown: -1,
            eruption_tick: -1,
        }
    }
}
/// `BrushableBlockEntity`: the loot table is resolved on the first brush.
#[derive(Clone, Debug, Default)]
pub struct Brushable {
    /// The loot table, unresolved.
    pub loot_table: Option<horizon_core::nbt::Tag>,
    /// The loot table seed.
    pub table_seed_tag: Option<horizon_core::nbt::Tag>,
    /// The item revealed once brushed.
    pub item: Option<ItemStack>,
    /// Direction's legacy network id; not saved to disk by vanilla.
    pub hit_direction: Option<i32>,
}
/// `ShelfBlockEntity`'s displayed slots and alignment flag.
#[derive(Clone, Debug, Default)]
pub struct Shelf {
    /// The displayed items.
    pub items: [Option<ItemStack>; 3],
    /// Whether the items sit at the bottom.
    pub align_to_bottom: bool,
}
/// `ChiseledBookShelfBlockEntity`: six slots and `lastInteractedSlot`.
#[derive(Clone, Debug, PartialEq)]
pub struct ChiseledBookshelf {
    /// The books.
    pub items: [Option<ItemStack>; 6],
    /// The slot interacted with last; -1 for none.
    pub last_slot: i32,
}
impl Default for ChiseledBookshelf {
    fn default() -> Self {
        Self {
            items: Default::default(),
            last_slot: -1,
        }
    }
}
/// `TheEndGatewayBlockEntity`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EndGateway {
    /// Ticks it has been open.
    pub age: i64,
    /// The configured exit.
    pub exit_portal: Option<[i32; 3]>,
    /// Whether it teleports exactly to the exit.
    pub exact_teleport: bool,
}
/// `CampfireBlockEntity`: four cooking slots, each with its
/// `cookingProgress` and `cookingTime` (the recipe's).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Campfire {
    /// What is cooking.
    pub items: [Option<ItemStack>; 4],
    /// Cooking progress of each slot.
    pub progress: [i32; 4],
    /// Cooking time of each recipe.
    pub total: [i32; 4],
}
/// `SkullBlockEntity`: the player profile the head shows (kept as loaded:
/// a compound, or a string when it names a player only), the note block
/// sound and `custom_name`.
#[derive(Clone, Debug, Default)]
pub struct Skull {
    /// The profile as loaded.
    pub profile: Option<horizon_core::nbt::Tag>,
    /// The note block sound it plays.
    pub note_block_sound: Option<String>,
    /// Its custom name.
    pub custom_name: Option<horizon_core::nbt::Tag>,
    /// What `profile` draws, read from it once rather than every frame.
    pub skin: Option<SkullSkin>,
}
/// `SkullBlockRenderer.getPlayerSkin` of a head's profile: its skin's URL
/// with the `skins/<sha1>` sprite it downloads to, and the
/// `DefaultPlayerSkin` drawn until that sprite is there (steve for a
/// profile with no id).
#[derive(Clone, Debug)]
pub struct SkullSkin {
    /// The skin's URL and the sprite path it downloads to.
    pub download: Option<(String, String)>,
    /// `ResolvableProfile.nameOrId` when the profile is `Dynamic` (a name or
    /// an id only): the key `skins::Resolver` resolves it by.
    pub dynamic: Option<NameOrId>,
    /// `PlayerSkin.Patch.body`: the profile's `texture`, a resource pack
    /// texture drawn instead of any skin.
    pub texture: Option<String>,
    /// `PlayerSkin.Patch.model` decoded beside the texture (`slim` is
    /// `Some(true)`, `wide` `Some(false)`); a malformed model drops only
    /// itself, as every patch field drops individually in vanilla.
    pub slim: Option<bool>,
    /// The default skin drawn until the sprite is there.
    pub fallback: &'static str,
}
/// `Either<String, UUID>`: the key a `Dynamic` `ResolvableProfile` resolves
/// by (`ResolvableProfile.nameOrId`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum NameOrId {
    /// A player name.
    Name(String),
    /// A player UUID.
    Id(u128),
}
/// `CrafterBlockEntity`: nine slots that can be disabled, the powered flag
/// and the ticks left in the crafting animation.
#[derive(Clone, Debug, Default)]
pub struct Crafter {
    /// The slots.
    pub items: [Option<ItemStack>; 9],
    /// Which slots are disabled.
    pub disabled: [bool; 9],
    /// `containerData` slot 9 as saved (`triggered`): any int, triggered
    /// only at 1 ([`Crafter::is_triggered`]).
    pub triggered: i32,
    /// Ticks left in the craft animation.
    pub crafting_ticks: i32,
    /// The block state's `triggered` when last ticked (not saved): the block
    /// entity flag follows it only when it changes (`CrafterBlock.neighborChanged`).
    pub state_triggered: Option<bool>,
}
impl Crafter {
    /// `CrafterBlockEntity.isTriggered`: `containerData.get(9) == 1`.
    pub fn is_triggered(&self) -> bool {
        self.triggered == 1
    }
}
#[derive(Clone, Debug, Default)]
/// A banner's data.
pub struct Banner {
    /// The pattern layers.
    pub layers: Vec<BannerLayer>,
    /// `CustomName` as `ComponentSerialization.CODEC` read it (a plain string or
    /// a component object), which `MapBanner.fromWorld` keeps as its name.
    pub name: Option<horizon_core::nbt::Tag>,
    /// Components not consumed by BannerBlockEntity's implicit fields.
    pub components: horizon_core::nbt::Compound,
}
/// `CreakingHeartBlockEntity` (the logic is in `game/mobs/creaking.rs`).
#[derive(Clone, Debug, Default)]
pub struct CreakingHeart {
    /// The protector: its entity id once resolved, and its UUID (the saved form).
    pub creaking: Option<(Option<u32>, [i32; 4])>,
    /// Ticks the heart has existed.
    pub ticks_existed: i64,
    /// Its tick counter.
    pub ticker: i32,
    /// Ticks left of the hurt effect (`emitter`) and where it heads.
    pub emitter: i32,
    /// Where the hurt effect heads.
    pub emitter_target: Option<[f64; 3]>,
    /// The comparator signal.
    pub output_signal: i32,
}
#[derive(Clone, Debug, Default)]
/// A lectern's.
pub struct Lectern {
    /// The book.
    pub book: Option<ItemStack>,
    /// The open page.
    pub page: i32,
}
#[derive(Clone, Debug, Default)]
/// A beacon's.
pub struct Beacon {
    /// The pyramid levels.
    pub levels: i32,
    /// Effect ids (`minecraft:speed`).
    pub primary: Option<String>,
    /// The secondary effect id.
    pub secondary: Option<String>,
    /// Beam sections (RGB colour, height) and the ones being rebuilt.
    pub sections: Vec<(u32, i32)>,
    /// The sections being rebuilt.
    pub checking: Vec<(u32, i32)>,
    /// The height last checked.
    pub last_check_y: i32,
}
#[derive(Clone, Debug, Default)]
/// A jukebox's.
pub struct Jukebox {
    /// `JukeboxBlockEntity`'s one slot (`ContainerSingleItem`), so a hopper or
    /// a dropper reaches it as it reaches any container.
    pub items: [Option<ItemStack>; 1],
    /// `ticks_since_song_started`, while a song plays.
    pub ticks: i64,
    /// `JukeboxBlockEntity.saveAdditional` writes the clock only when its song
    /// reference exists. Keep this separate from legacy playback adoption.
    pub song_clock_present: bool,
    /// Whether the song plays.
    pub playing: bool,
    /// A clock a save brought back, not playing yet: `setSongWithoutPlaying`
    /// keeps the song and its clock without the sound's level event 1010.
    pub loaded_clock: bool,
}
impl Jukebox {
    /// `JukeboxBlockEntity.getTheItem`: the disc it holds.
    pub fn record(&self) -> Option<&ItemStack> {
        self.items[0].as_ref()
    }
}
/// `BrewingStandBlockEntity` state. Slots: 0-2 bottles, 3 ingredient, 4 fuel.
#[derive(Clone, Debug, Default)]
pub struct BrewingStand {
    /// Bottles 0-2, ingredient 3, fuel 4.
    pub items: [Option<ItemStack>; 5],
    /// Ticks the brew has taken.
    pub brew_time: i32,
    /// Ticks it takes.
    pub total_brew_time: i32,
    /// Fuel left.
    pub fuel: i32,
    /// Fuel the last item gave.
    pub total_fuel: i32,
    /// Brewing speed.
    pub speed: f32,
    /// The ingredient's item name.
    pub ingredient: Option<Arc<str>>,
    /// Which bottle slots were filled last tick.
    pub last_bottles: Option<[bool; 3]>,
}
/// One sign side (`SignText`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignText {
    /// The four lines as plain text.
    pub lines: [String; 4],
    /// `DyeColor` id.
    pub color: u8,
    /// Whether the text glows.
    pub glowing: bool,
    /// The `click_event` in each line's component style, as saved.
    pub click: [Option<Tag>; 4],
    /// Each line's saved component when it is more than plain text (a colour,
    /// siblings, a list), so its style survives loading, saving and the
    /// network. See `SignText::message` for a line edited since.
    pub saved: [Option<SavedLine>; 4],
    /// Each line's filtered copy (`filtered_messages`), kept when a loaded
    /// sign carries one that differs from its messages, so it survives
    /// loading, saving and the network to a filtering client. `None` where
    /// the filtered copy is the message itself. Horizon generates no
    /// filtered copy of its own (an edit clears it), so this is the loaded
    /// copy only.
    pub filtered: [Option<SavedLine>; 4],
}
/// A sign line's saved component and the text it showed when it was read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedLine {
    /// The text it showed.
    pub text: String,
    /// The component as saved.
    pub component: Tag,
}
/// `SignBlockEntity` / `HangingSignBlockEntity` data.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SignData {
    /// Whether it is a hanging sign.
    pub hanging: bool,
    /// The front side.
    pub front: SignText,
    /// The back side.
    pub back: SignText,
    /// Whether the text is waxed.
    pub waxed: bool,
    /// `allow_op_features`: the sign's click events may run commands.
    pub allow_op_features: bool,
    /// `playerWhoMayEdit`: the one player whose editor is on this sign, as a
    /// UUID. Every other player's click, write and applicator is refused
    /// while it is set. Not saved (vanilla keeps it out of the NBT).
    pub allowed_editor: Option<u128>,
}
/// `VibrationInfo`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Info {
    /// The event name.
    pub event: &'static str,
    /// How far it was felt.
    pub distance: f32,
    /// Where it happened.
    pub pos: [f64; 3],
    /// The live source entity.
    pub source: Option<EventSource>,
    /// The live projectile owner.
    pub owner: Option<Who>,
    /// `uuid`: the source's saved identity (`source`), taken when the event
    /// was posted. `source` is the live entity and comes back `None` on load.
    pub source_uuid: Option<[i32; 4]>,
    /// `projectileOwnerUuid` (`projectile_owner`), likewise beside `owner`.
    pub owner_uuid: Option<[i32; 4]>,
}
/// `VibrationSelector`: the closest, then highest-frequency candidate of a tick.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Selector {
    /// The chosen vibration and its frequency.
    pub current: Option<(Info, i64)>,
}
/// `VibrationSystem.Data`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Data {
    /// The vibration in flight.
    pub current: Option<Info>,
    /// Ticks it has travelled.
    pub travel: i32,
    /// The tick's selector.
    pub selector: Selector,
    /// Whether the particle is reloaded.
    pub reload_particle: bool,
}
/// Which sculk block entity this is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SculkKind {
    /// A sculk sensor.
    Sensor,
    /// A calibrated sculk sensor.
    Calibrated,
    /// A sculk shrieker.
    Shrieker,
    /// A sculk catalyst.
    Catalyst,
}
/// `SculkSensorBlockEntity`, `CalibratedSculkSensorBlockEntity`,
/// `SculkShriekerBlockEntity` and `SculkCatalystBlockEntity`.
#[derive(Clone, Debug)]
pub struct SculkEntity {
    /// Which one.
    pub kind: SculkKind,
    /// Its vibration data.
    pub vibration: Data,
    /// `last_vibration_frequency` (sensors).
    pub last_frequency: i32,
    /// `warning_level` (shriekers).
    pub warning_level: i32,
    /// The catalyst's charge cursors.
    pub spreader: SculkSpreader,
}
/// `SpawnData.CustomSpawnRules`: the block and sky light the spawn block
/// must have (inclusive ranges within 0..=15).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CustomSpawnRules {
    /// Block light, inclusive.
    pub block: (i32, i32),
    /// Sky light, inclusive.
    pub sky: (i32, i32),
}
/// `SpawnData`: the entity to spawn, optional light rules and an equipment
/// table (kept as loaded).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpawnData {
    /// The entity to spawn.
    pub entity: Compound,
    /// The light rules.
    pub custom_spawn_rules: Option<CustomSpawnRules>,
    /// The equipment table as loaded.
    pub equipment: Option<Tag>,
}
/// Which `SpawnData` is next: one of the potentials (the same object in
/// vanilla, so changing it changes the potential) or its own.
#[derive(Clone, Debug, PartialEq)]
pub enum Next {
    /// One of the potentials, by index.
    Potential(usize),
    /// Its own data.
    Own(SpawnData),
}
/// `BaseSpawner`.
#[derive(Clone, Debug, PartialEq)]
pub struct Spawner {
    /// Ticks to the next spawn.
    pub spawn_delay: i32,
    /// `SpawnPotentials`: data and weight.
    pub potentials: Vec<(SpawnData, i32)>,
    /// The next spawn.
    pub next: Option<Next>,
    /// The shortest delay after a spawn.
    pub min_spawn_delay: i32,
    /// The longest delay.
    pub max_spawn_delay: i32,
    /// How many spawn at once.
    pub spawn_count: i32,
    /// The most entities allowed nearby.
    pub max_nearby_entities: i32,
    /// How near a player must be.
    pub required_player_range: i32,
    /// How far from the spawner entities appear.
    pub spawn_range: i32,
    /// The client copy's delay (`spawnDelay` on the client level), which
    /// speeds the spin up as the next spawn nears.
    pub client_delay: i32,
    /// The display's spin.
    pub spin: f64,
    /// The previous tick's spin.
    pub o_spin: f64,
}
impl Default for Spawner {
    fn default() -> Self {
        Self {
            spawn_delay: 20,
            potentials: Vec::new(),
            next: None,
            min_spawn_delay: 200,
            max_spawn_delay: 800,
            spawn_count: 4,
            max_nearby_entities: 6,
            required_player_range: 16,
            spawn_range: 4,
            client_delay: 20,
            spin: 0.0,
            o_spin: 0.0,
        }
    }
}
/// `TrialSpawnerConfig`.
#[derive(Clone, Debug, PartialEq)]
pub struct TrialConfig {
    /// How far mobs may appear.
    pub spawn_range: i32,
    /// Mobs per round.
    pub total_mobs: f32,
    /// Mobs at once.
    pub simultaneous_mobs: f32,
    /// Extra mobs per player.
    pub total_mobs_added_per_player: f32,
    /// Extra simultaneous mobs per player.
    pub simultaneous_mobs_added_per_player: f32,
    /// Ticks between spawns.
    pub ticks_between_spawn: i32,
    /// The spawn data and weights.
    pub spawn_potentials: Vec<(SpawnData, i32)>,
    /// The loot tables and their weights.
    pub loot_tables_to_eject: Vec<(String, i32)>,
    /// The ominous loot table.
    pub items_to_drop_when_ominous: String,
}
impl Default for TrialConfig {
    /// `TrialSpawnerConfig.Builder`'s defaults.
    fn default() -> Self {
        Self {
            spawn_range: 4,
            total_mobs: 6.0,
            simultaneous_mobs: 2.0,
            total_mobs_added_per_player: 2.0,
            simultaneous_mobs_added_per_player: 1.0,
            ticks_between_spawn: 40,
            spawn_potentials: Vec::new(),
            loot_tables_to_eject: vec![
                ("minecraft:spawners/trial_chamber/consumables".into(), 1),
                ("minecraft:spawners/trial_chamber/key".into(), 1),
            ],
            items_to_drop_when_ominous:
                "minecraft:spawners/trial_chamber/items_to_drop_when_ominous".into(),
        }
    }
}
/// A `Holder<TrialSpawnerConfig>` as saved: a registry id
/// (`minecraft:trial_chamber/breeze/normal`) or an inline config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConfigSlot {
    /// The value as loaded, written back as is; None for the default.
    pub saved: Option<Tag>,
    /// The parsed config.
    pub config: TrialConfig,
}
/// `TrialSpawner` with its `TrialSpawnerStateData`.
#[derive(Clone, Debug, PartialEq)]
pub struct TrialSpawner {
    /// The normal config.
    pub normal: ConfigSlot,
    /// The ominous config.
    pub ominous: ConfigSlot,
    /// Cooldown ticks after a round.
    pub target_cooldown_length: i32,
    /// How near a player must be.
    pub required_player_range: i32,
    /// The players detected.
    pub detected_players: Vec<Uuid>,
    /// The mobs spawned.
    pub current_mobs: Vec<Uuid>,
    /// When the cooldown ends, in game time.
    pub cooldown_ends_at: i64,
    /// When the next mob spawns.
    pub next_mob_spawns_at: i64,
    /// Mobs spawned this round.
    pub total_mobs_spawned: i32,
    /// The next spawn.
    pub next_spawn_data: Option<SpawnData>,
    /// The loot table being ejected.
    pub ejecting_loot_table: Option<String>,
    /// `isOminous`, set from the block on every server tick.
    pub is_ominous: bool,
    /// The server's display entity exists (`getOrCreateDisplayEntity`): it is
    /// made once per loaded block entity and kept.
    pub has_display: bool,
    /// The display's spin.
    pub spin: f64,
    /// The previous tick's spin.
    pub o_spin: f64,
    /// `getDispensingItems`, kept once rolled (not saved): the ominous items
    /// and their weights (the rolled counts).
    pub dispensing: Option<Vec<ItemStack>>,
}
impl Default for TrialSpawner {
    fn default() -> Self {
        Self {
            normal: ConfigSlot::default(),
            ominous: ConfigSlot::default(),
            target_cooldown_length: 36000,
            required_player_range: 14,
            detected_players: Vec::new(),
            current_mobs: Vec::new(),
            cooldown_ends_at: 0,
            next_mob_spawns_at: 0,
            total_mobs_spawned: 0,
            next_spawn_data: None,
            ejecting_loot_table: None,
            is_ominous: false,
            has_display: false,
            spin: 0.0,
            o_spin: 0.0,
            dispensing: None,
        }
    }
}
/// `VaultConfig`.
#[derive(Clone, Debug, PartialEq)]
pub struct VaultConfig {
    /// The loot table.
    pub loot_table: String,
    /// How near a player activates it.
    pub activation_range: f64,
    /// How far a player leaves it.
    pub deactivation_range: f64,
    /// None when the config has no key (`ItemStack.EMPTY`): the vault never opens.
    pub key_item: Option<ItemStack>,
    /// The loot table shown instead.
    pub override_loot_table_to_display: Option<String>,
}
/// `VaultBlockEntity`: its config, server data and shared data.
#[derive(Clone, Debug, PartialEq)]
pub struct Vault {
    /// The config.
    pub config: VaultConfig,
    /// `VaultServerData`, oldest rewarded player first.
    pub rewarded_players: Vec<Uuid>,
    /// When the state update resumes.
    pub state_updating_resumes_at: i64,
    /// Popped from the end.
    pub items_to_eject: Vec<ItemStack>,
    /// How many ejections the round needs.
    pub total_ejections_needed: i32,
    /// The last failed key insert.
    pub last_insert_fail_timestamp: i64,
    /// `VaultSharedData`.
    pub display_item: Option<ItemStack>,
    /// The players in range.
    pub connected_players: Vec<Uuid>,
    /// The particle range.
    pub connected_particles_range: f64,
    /// The shared data changed since the last tick sent it.
    pub shared_dirty: bool,
    /// `VaultClientData`: the display item's spin and the previous tick's, in degrees.
    pub spin: f32,
    /// The previous tick's spin.
    pub o_spin: f32,
}
/// `BeehiveBlockEntity`: the bees inside and the flower one of them knew.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Beehive {
    /// The bees inside.
    pub bees: Vec<Occupant>,
    /// The flower a bee knew.
    pub flower: Option<[i32; 3]>,
}
/// `BeehiveBlockEntity.Occupant`: a bee's tag (with its `id`), its time in
/// the hive and the time it stays at least.
#[derive(Clone, Debug, PartialEq)]
pub struct Occupant {
    /// The bee's tag, with its id.
    pub entity_data: Tag,
    /// Ticks it has been inside.
    pub ticks_in_hive: i32,
    /// Ticks it stays at least.
    pub min_ticks_in_hive: i32,
}
#[derive(Clone, Debug, PartialEq)]
/// A command block's.
pub struct CommandBlock {
    /// The command.
    pub command: String,
    /// How many times it succeeded.
    pub success_count: i32,
    /// `CustomName` as saved (a text component).
    pub custom_name: Option<Tag>,
    /// Whether the output is tracked.
    pub track_output: bool,
    /// The last output.
    pub last_output: Option<Text>,
    /// Whether to update the last execution time.
    pub update_last_execution: bool,
    /// The game time of the last run, -1 for none.
    pub last_execution: i64,
    /// Whether it is powered.
    pub powered: bool,
    /// Whether it repeats.
    pub auto: bool,
    /// Whether its condition was met.
    pub condition_met: bool,
}
