//! Pinned generation-status identities and ordering. A status describes progress;
//! assigning one does not execute its generation task or implement lighting.
use std::io;
use {
    crate::{compression::invalid, heightmap::HeightmapType},
    horizon_core::nbt::Tag,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
/// How far a chunk's generation has come.
pub enum ChunkStatus {
    #[default]
    /// Nothing yet.
    Empty,
    /// Structure starts placed.
    StructureStarts,
    /// Their references resolved.
    StructureReferences,
    /// Biomes filled.
    Biomes,
    /// Terrain shaped.
    Terrain,
    /// Features placed.
    Features,
    /// Light data prepared.
    InitializeLight,
    /// Light computed.
    Light,
    /// Spawn positions set.
    Spawn,
    /// Everything done.
    Full,
}
impl ChunkStatus {
    /// How many chunks away structures may reach.
    pub const MAX_STRUCTURE_DISTANCE: i32 = 8;
    /// The heightmaps kept once generation ends.
    pub const FINAL_HEIGHTMAPS: [HeightmapType; 4] = [
        HeightmapType::WorldSurface,
        HeightmapType::OceanFloor,
        HeightmapType::MotionBlocking,
        HeightmapType::MotionBlockingNoLeaves,
    ];
    /// Every status, in order.
    pub const ALL: [Self; 10] = [
        Self::Empty,
        Self::StructureStarts,
        Self::StructureReferences,
        Self::Biomes,
        Self::Terrain,
        Self::Features,
        Self::InitializeLight,
        Self::Light,
        Self::Spawn,
        Self::Full,
    ];
    /// Its index in that order.
    pub fn index(self) -> usize {
        self as usize
    }
    /// The status before it.
    pub fn parent(self) -> Self {
        Self::ALL[self.index().saturating_sub(1)]
    }
    /// Its identifier.
    pub fn name(self) -> &'static str {
        match self {
            Self::Empty => "minecraft:empty",
            Self::StructureStarts => "minecraft:structure_starts",
            Self::StructureReferences => "minecraft:structure_references",
            Self::Biomes => "minecraft:biomes",
            Self::Terrain => "minecraft:terrain",
            Self::Features => "minecraft:features",
            Self::InitializeLight => "minecraft:initialize_light",
            Self::Light => "minecraft:light",
            Self::Spawn => "minecraft:spawn",
            Self::Full => "minecraft:full",
        }
    }
    /// Registry-codec lookup: unknown or invalid identifiers are errors.
    pub fn parse(name: &str) -> io::Result<Self> {
        let path = match name.split_once(':') {
            Some(("" | "minecraft", path)) => path,
            None => name,
            _ => return Err(invalid("unknown chunk status namespace")),
        };
        Self::ALL
            .into_iter()
            .find(|status| status.name().strip_prefix("minecraft:") == Some(path))
            .ok_or_else(|| invalid("unknown chunk status"))
    }
    /// Direct native byName lookup uses the registry's empty-status fallback.
    pub fn by_name(name: &str) -> Self {
        Self::parse(name).unwrap_or_default()
    }
    /// From its saved string.
    pub fn from_nbt(tag: &Tag) -> io::Result<Self> {
        let Tag::String(name) = tag else {
            return Err(invalid("chunk status is not a string"));
        };
        Self::parse(
            &name
                .to_string()
                .map_err(|error| invalid(error.to_string()))?,
        )
    }
    /// This status as its saved string tag.
    pub fn to_nbt(self) -> Tag {
        Tag::String(self.name().into())
    }
    /// Whether this is the full level chunk status.
    pub fn is_level_chunk(self) -> bool {
        self == Self::Full
    }
    /// The heightmaps kept at this status.
    pub fn heightmaps(self) -> &'static [HeightmapType] {
        if self >= Self::Terrain {
            &Self::FINAL_HEIGHTMAPS
        } else {
            &[HeightmapType::WorldSurfaceWg, HeightmapType::OceanFloorWg]
        }
    }
}
