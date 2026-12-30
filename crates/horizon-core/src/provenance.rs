//! Portable item provenance vocabulary and the opt-in disk codec scope.
use std::cell::Cell;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::Range;
use std::path::Path;
use std::sync::{Arc, OnceLock};

/// /// The slot of a block that holds the stack itself.
pub const BLOCK_SELF_SLOT: u16 = u16::MAX;

/// /// The NBT key a stack's id is saved under.
pub const STACK_ID_NBT_KEY: &str = "horizon:stack_id";

/// An instance number and sequence attached to a stack. Stack value equality
/// and hashing ignore this metadata. Use `same_id` or `raw` for identity keys.
#[derive(Clone, Copy, Default)]
#[repr(transparent)]
pub struct StackId(u64);

impl StackId {
    const SEQ_BITS: u32 = 52;
    const SEQ_MASK: u64 = (1 << Self::SEQ_BITS) - 1;

    /// Sentinel for a stack without a provenance identity.
    pub const NONE: Self = Self(0);

    /// From its raw bits.
    pub const fn from_raw(raw: u64) -> Self {
        Self(raw)
    }

    /// Packs the low 12 bits of `instance` and the low 52 bits of `seq`.
    pub const fn new(instance: u16, seq: u64) -> Self {
        Self(((instance as u64) << Self::SEQ_BITS) | (seq & Self::SEQ_MASK))
    }

    /// Its raw bits.
    pub const fn raw(self) -> u64 {
        self.0
    }

    /// Whether it is a real id, not none.
    pub const fn is_tracked(self) -> bool {
        self.0 != 0
    }

    /// Its instance.
    pub const fn instance(self) -> u16 {
        (self.0 >> Self::SEQ_BITS) as u16
    }

    /// Its sequence.
    pub const fn seq(self) -> u64 {
        self.0 & Self::SEQ_MASK
    }

    /// Whether two ids are the same.
    pub const fn same_id(self, other: Self) -> bool {
        self.0 == other.0
    }
}

impl PartialEq for StackId {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl Eq for StackId {}
impl Hash for StackId {
    fn hash<H: Hasher>(&self, _: &mut H) {}
}
impl fmt::Debug for StackId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_tracked() {
            write!(f, "StackId({:#018x})", self.0)
        } else {
            f.write_str("StackId(0)")
        }
    }
}

thread_local! {
    static DISK_CODEC_DEPTH: Cell<u32> = const { Cell::new(0) };
}

/// Enable provenance metadata for item codecs called synchronously in `f`.
/// Nested scopes and unwinding restore the caller's previous state.
pub fn with_disk_codec<R>(f: impl FnOnce() -> R) -> R {
    struct RestoreDepth<'a>(&'a Cell<u32>, u32);

    impl Drop for RestoreDepth<'_> {
        fn drop(&mut self) {
            self.0.set(self.1);
        }
    }

    DISK_CODEC_DEPTH.with(|depth| {
        let previous = depth.get();
        depth.set(previous + 1);
        let _restore = RestoreDepth(depth, previous);
        f()
    })
}

/// Whether a disk codec is running.
pub fn in_disk_codec() -> bool {
    DISK_CODEC_DEPTH.get() != 0
}

#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
/// Where a stack sits.
pub enum Location {
    /// In a player's inventory slot.
    PlayerSlot {
        /// The player.
        player: u128,
        /// The slot.
        slot: u16,
    },
    /// In their ender chest.
    EnderChest {
        /// The player.
        player: u128,
        /// The slot.
        slot: u16,
    },
    /// In a block entity.
    Block {
        /// The dimension.
        dim: u32,
        /// The block position.
        pos: [i32; 3],
        /// The slot.
        slot: u16,
    },
    /// In an entity.
    Entity {
        /// The id.
        uuid: u128,
        /// The slot.
        slot: u16,
    },
    /// Inside another stack.
    Nested {
        /// The stack holding it.
        within: StackId,
        /// Its index there.
        index: u16,
    },
}

impl Location {
    /// Whether two locations are the same slot.
    pub fn same_slot(self, other: Self) -> bool {
        match (self, other) {
            (Self::PlayerSlot { player: a, slot: x }, Self::PlayerSlot { player: b, slot: y })
            | (Self::EnderChest { player: a, slot: x }, Self::EnderChest { player: b, slot: y })
            | (Self::Entity { uuid: a, slot: x }, Self::Entity { uuid: b, slot: y }) => {
                (a, x) == (b, y)
            }
            (
                Self::Block {
                    dim: a,
                    pos: p,
                    slot: x,
                },
                Self::Block {
                    dim: b,
                    pos: q,
                    slot: y,
                },
            ) => (a, p, x) == (b, q, y),
            (
                Self::Nested {
                    within: a,
                    index: x,
                },
                Self::Nested {
                    within: b,
                    index: y,
                },
            ) => a.same_id(b) && x == y,
            _ => false,
        }
    }
}

#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
/// What is counted, for a census.
pub enum Place {
    /// Player.
    Player(
        /// The id.
        u128,
    ),
    /// A chunk's.
    Chunk {
        /// The dimension.
        dim: u32,
        /// cx.
        cx: i32,
        /// cz.
        cz: i32,
    },
    /// A chunk's entities.
    EntityChunk {
        /// The dimension.
        dim: u32,
        /// cx.
        cx: i32,
        /// cz.
        cz: i32,
    },
    /// Mod.
    Mod(
        /// The name.
        &'static str,
    ),
}

#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
/// The pass a census is in.
pub enum Pass {
    /// Loading from disk.
    Load,
    /// Saving to disk.
    Save,
    /// Unloading.
    Unload,
}

#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
/// Who changed something.
pub enum Actor {
    /// A player.
    Player {
        /// The id.
        uuid: u128,
        /// Whether they are in creative.
        creative: bool,
        /// Their permission level.
        op: u8,
    },
    /// The server.
    Server,
    /// A command.
    Command {
        /// Who ran it, if anyone.
        by: Option<u128>,
    },
    /// A mod.
    Mod,
}

#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
/// Why.
pub enum Cause {
    /// A menu click.
    Click {
        /// The menu type.
        menu: i32,
        /// The click mode.
        mode: u8,
    },
    /// The creative inventory.
    CreativeSlot,
    /// Picking an item up.
    Pickup,
    /// Dropping one.
    Drop,
    /// A command.
    Command,
    /// A mod's write.
    ModWrite,
    /// A destruction.
    /// Destroy.
    Destroy(
        /// What destroyed it.
        Destroy,
    ),
    /// Placing a block.
    Place,
    /// A tick.
    Tick,
}

#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
/// What destroyed a stack.
pub enum Destroy {
    /// Despawned.
    Despawn,
    /// Burned.
    Burn,
    /// Fell into the void.
    Void,
    /// Damaged.
    Damage,
    /// Blown up.
    Explosion,
    /// Used up.
    Used,
    /// The block broke.
    Broke,
    /// A command.
    Command,
}

#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
/// Where a held stack came from.
pub enum Origin {
    /// Kept from before.
    Kept,
    /// Newly made.
    Fresh,
    /// Copied from another stack.
    /// CopyOf.
    CopyOf(
        /// The stack.
        StackId,
    ),
}

#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
/// What made a new stack.
pub enum MintSource {
    /// Nobody says.
    Unattributed,
    /// Adopted from an existing stack.
    Adopted,
    /// The creative inventory.
    Creative,
    /// A command.
    Command,
    /// A menu.
    /// Menu.
    Menu(
        /// The value.
        i32,
    ),
    /// A block break.
    BlockBreak,
    /// Crafting.
    Craft,
    /// Smelting.
    Smelt,
    /// A mob's drop.
    MobDrop,
    /// A loot chest.
    LootChest,
    /// Trading.
    Trade,
    /// Fishing.
    Fishing,
    /// A copy.
    Copy,
    /// A mod.
    Mod,
}

#[derive(Clone, Debug)]
/// A stack as the ledger sees it.
pub struct Held {
    /// Where it is.
    pub at: Location,
    /// Its id.
    pub id: StackId,
    /// Its item.
    pub item: Arc<str>,
    /// Its count.
    pub count: u32,
    /// Its most.
    pub max: u32,
    /// Where it came from.
    pub origin: Origin,
}

#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
/// One change to stacks.
pub struct Transaction<'a> {
    /// The tick.
    pub tick: u64,
    /// Who.
    pub actor: Actor,
    /// Why.
    pub cause: Cause,
    /// Whether it happened while the world saved.
    pub closed: bool,
    /// The player whose whole inventory this covers.
    pub player_view: Option<u128>,
    /// The stacks before.
    pub before: &'a [Held],
    /// The stacks after.
    pub after: &'a [Held],
    /// The stacks destroyed.
    pub destroyed: &'a [Held],
    /// What minted new stacks.
    pub mint: MintSource,
}

impl<'a> Transaction<'a> {
    /// A transaction at a tick.
    pub fn new(tick: u64, actor: Actor, cause: Cause) -> Self {
        Self {
            tick,
            actor,
            cause,
            closed: false,
            player_view: None,
            before: &[],
            after: &[],
            destroyed: &[],
            mint: MintSource::Unattributed,
        }
    }
    /// While the world saved.
    pub fn closed(mut self, closed: bool) -> Self {
        self.closed = closed;
        self
    }

    /// The player whose complete inventory this view covers.
    pub fn player_view(mut self, player: u128) -> Self {
        self.player_view = Some(player);
        self
    }

    /// With the stacks before.
    pub fn before(mut self, before: &'a [Held]) -> Self {
        self.before = before;
        self
    }

    /// With the stacks after.
    pub fn after(mut self, after: &'a [Held]) -> Self {
        self.after = after;
        self
    }

    /// With the stacks destroyed.
    pub fn destroyed(mut self, destroyed: &'a [Held]) -> Self {
        self.destroyed = destroyed;
        self
    }

    /// With what minted new stacks.
    pub fn mint(mut self, mint: MintSource) -> Self {
        self.mint = mint;
        self
    }
}

#[derive(Clone, Copy, Debug)]
/// A count of the stacks held.
pub struct Census<'a> {
    /// The tick.
    pub tick: u64,
    /// The pass.
    pub pass: Pass,
    /// What is counted.
    pub place: Place,
    /// The stacks held.
    pub held: &'a [Held],
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
/// What the ledger tracks.
pub struct Policy {
    /// Whether trackable stacks are tracked.
    pub track_stackables: bool,
    /// The items tracked.
    pub tracked: Arc<[Arc<str>]>,
    /// The items watched.
    pub watched: Arc<[Arc<str>]>,
    /// Whether to quarantine.
    pub quarantine: bool,
    /// The items whose mints are noted.
    pub mint_items: Arc<[Arc<str>]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
#[non_exhaustive]
/// A verdict on a transaction.
pub enum Verdict {
    /// It may go on.
    Allow,
    /// It is flagged.
    Flag,
    /// It is refused.
    Deny,
}

#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
/// Why the ledger flushes.
pub enum Flush {
    /// A periodic flush.
    Periodic,
    /// A save.
    Save,
    /// Shutdown.
    Shutdown,
}

#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
/// What an alert is about.
/// One alert.
pub enum AlertKind {
    /// A stack came back.
    Resurrection,
    /// Two stacks claim a slot.
    LocationCollision,
    /// A count grew without a source.
    CountInflation,
    /// Storage degraded.
    StorageDegraded,
    /// A stack moved impossibly.
    Velocity,
}

#[derive(Clone, Debug)]
/// One alert.
pub struct Alert {
    /// The kind.
    pub kind: AlertKind,
    /// The tick.
    pub tick: u64,
    /// Its id.
    pub id: StackId,
    /// Its item.
    pub item: Arc<str>,
    /// Who.
    pub actor: Option<Actor>,
    /// The details.
    pub detail: String,
    /// Whether it is from after a crash.
    pub post_crash: bool,
}

#[derive(Clone, Debug)]
/// A new stack.
pub struct Minted {
    /// The tick.
    pub tick: u64,
    /// Its id.
    pub id: StackId,
    /// Its item.
    pub item: Arc<str>,
    /// Its count.
    pub count: u32,
    /// Its source.
    pub source: MintSource,
    /// Who.
    pub actor: Actor,
    /// Where it is.
    pub at: Location,
}

#[derive(Clone, Debug)]
#[non_exhaustive]
/// An operator query.
pub enum Query {
    /// The ledger's status.
    Status,
    /// Trace.
    Trace(
        /// The stack.
        StackId,
    ),
    /// Recent alerts.
    Alerts {
        /// How many at most.
        limit: usize,
    },
    /// Quarantine.
    Quarantine(
        /// The stack.
        StackId,
    ),
    /// Release.
    Release(
        /// The stack.
        StackId,
    ),
}

#[derive(Clone, Debug)]
/// A query's answer.
pub struct Report {
    /// Its lines.
    pub lines: Vec<String>,
    /// Whether it is finished.
    pub done: bool,
}

/// Where the ledger sends what it sees.
pub trait Sink: Send + Sync {
    /// Its policy.
    fn policy(&self) -> Policy;
    /// Reserves ids.
    fn reserve(&self, count: u32) -> Range<u64>;
    /// Judges a transaction.
    fn transaction(&self, t: &Transaction<'_>) -> Verdict;
    /// Records a census.
    fn census(&self, c: &Census<'_>);
    /// A destination census after admitting the named player's saved RootVehicle.
    /// Imported stacks come from that file's vehicle tree, before join hooks.
    fn census_vehicle_restore(&self, c: &Census<'_>, _player: u128, _imported: &[Held]) {
        self.census(c);
    }
    /// Collects alerts.
    fn alerts(&self, out: &mut Vec<Alert>);
    /// The level alerts go to.
    fn alert_level(&self) -> u8 {
        2
    }
    /// Notes a mint.
    fn minted(&self, _m: &Minted) {}
    /// Answers a query.
    fn query(&self, _ticket: u64, _q: &Query) -> Report {
        Report {
            lines: Vec::new(),
            done: true,
        }
    }
    /// Run an operator query with the server tick and its authenticated requester.
    fn query_as(&self, ticket: u64, query: &Query, _tick: u64, _actor: Actor) -> Report {
        self.query(ticket, query)
    }

    /// Whether the ledger has `id` live with `at` as its home. A sink that keeps no homes says
    /// no.
    fn live_at(&self, _id: StackId, _at: Location) -> bool {
        false
    }

    /// Collects finished reports.
    fn reports(&self, _out: &mut Vec<(u64, Report)>) {}
    /// Drain changes to the held-ID set. The first call supplies saved holds.
    fn standing(&self, _out: &mut Vec<(StackId, bool)>) {}
    /// Flushes.
    fn flush(&self, why: Flush);
}

#[non_exhaustive]
/// How loading the sink went.
pub enum Loaded {
    /// Off by config.
    Disabled,
    /// No loader is registered.
    MissingLoader,
    /// Active.
    Active(
        /// The sink.
        Arc<dyn Sink>,
    ),
    /// Error.
    Error(
        /// The text.
        String,
    ),
}

/// /// Loads the sink from the server config.
pub type Loader = fn(server_toml: &str, world_dir: &Path) -> Loaded;

static LOADER: OnceLock<Loader> = OnceLock::new();

/// Registers the loader; false if one is.
pub fn register_loader(loader: Loader) -> bool {
    LOADER.set(loader).is_ok()
}

/// Whether one is registered.
pub fn has_loader() -> bool {
    LOADER.get().is_some()
}

/// Loads the sink.
pub fn load(server_toml: &str, world_dir: &Path) -> Loaded {
    LOADER.get().map_or(Loaded::MissingLoader, |loader| {
        loader(server_toml, world_dir)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hash::DefaultHasher;
    use std::panic::catch_unwind;

    #[test]
    fn stack_id_packs_identity_without_changing_value_equality_or_hash() {
        let id = StackId::new(0xabc, 0xd_1234_5678_9abc);
        assert_eq!(id.raw(), 0xabcd_1234_5678_9abc);
        assert_eq!(id.instance(), 0xabc);
        assert_eq!(id.seq(), 0xd_1234_5678_9abc);
        assert!(id.same_id(StackId::from_raw(0xabcd_1234_5678_9abc)));
        assert!(!id.same_id(StackId::NONE));
        assert!(id.is_tracked());
        assert!(!StackId::default().is_tracked());
        assert_eq!(id, StackId::NONE);
        let mut hasher = DefaultHasher::new();
        let before = hasher.finish();
        id.hash(&mut hasher);
        assert_eq!(hasher.finish(), before);
    }

    #[test]
    fn disk_codec_is_thread_local_and_restores_each_scope_on_unwind() {
        assert!(!in_disk_codec());
        with_disk_codec(|| {
            assert!(in_disk_codec());
            assert!(!std::thread::spawn(in_disk_codec).join().unwrap());
            assert!(with_disk_codec(in_disk_codec));
            assert!(catch_unwind(|| with_disk_codec(|| panic!("inner scope"))).is_err());
            assert!(in_disk_codec());
        });
        assert!(!in_disk_codec());
        assert!(catch_unwind(|| with_disk_codec(|| panic!("outer scope"))).is_err());
        assert!(!in_disk_codec());
    }
}
