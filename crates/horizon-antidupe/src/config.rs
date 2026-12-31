use serde::{Deserialize, Serialize};
use std::path::Path;

/// What the antidupe does when it finds a duplicate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Only alert.
    #[default]
    Alert,
    /// Quarantine the duplicate.
    Quarantine,
    /// Enforce (unavailable in Phase 1).
    Enforce,
}

/// What to do with mod copies.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ModCopies {
    /// Allow mod copies.
    #[default]
    Allow,
    /// Alert on mod copies.
    Alert,
}

/// What to track.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Track {
    /// Track unstackable items.
    #[default]
    Unstackable,
    /// Track valuables.
    Valuables,
    /// Track all items.
    All,
}

/// The antidupe configuration.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Whether the antidupe is enabled.
    pub enabled: bool,
    /// What to do when a duplicate is found.
    pub mode: Mode,
    /// What to do with mod copies.
    pub mod_copies: ModCopies,
    /// What to track.
    pub track: Track,
    /// The watched items.
    pub watched: Vec<String>,
    /// The instance id.
    pub instance: u16,
    /// Whether to send alerts.
    pub alerts: bool,
    /// The alert level.
    pub alert_level: u8,
    /// The log path.
    pub log: String,
    /// The flush interval in milliseconds.
    pub flush_ms: u64,
    /// The checkpoint size in megabytes.
    pub checkpoint_mb: u64,
    /// The history size in megabytes.
    pub history_mb: u64,
    /// The history retention in days.
    pub history_days: u64,
    /// The velocity configuration.
    pub velocity: VelocityConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: false,
            mode: Mode::Alert,
            mod_copies: ModCopies::Allow,
            track: Track::Unstackable,
            watched: [
                "minecraft:diamond",
                "minecraft:diamond_ore",
                "minecraft:deepslate_diamond_ore",
                "minecraft:diamond_block",
                "minecraft:ancient_debris",
                "minecraft:netherite_scrap",
                "minecraft:netherite_ingot",
                "minecraft:netherite_block",
                "minecraft:emerald_block",
                "minecraft:beacon",
                "minecraft:nether_star",
                "minecraft:enchanted_golden_apple",
                "minecraft:shulker_shell",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            instance: 0,
            alerts: true,
            alert_level: 2,
            log: "logs/antidupe.log".into(),
            flush_ms: 1000,
            checkpoint_mb: 16,
            history_mb: 512,
            history_days: 30,
            velocity: VelocityConfig::default(),
        }
    }
}

impl Config {
    /// Returns whether this is the default configuration.
    pub fn is_default(&self) -> bool {
        self == &Self::default()
    }

    /// Checks the configuration.
    pub fn check(&self) -> Result<(), String> {
        if self.mode == Mode::Enforce {
            return Err(
                "antidupe.mode = \"enforce\" is unavailable in Phase 1; use \"alert\"".into(),
            );
        }
        if self.instance >= 4096 {
            return Err("antidupe.instance must be from 0 to 4095".into());
        }
        if self.flush_ms == 0 {
            return Err("antidupe.flush_ms must be above zero".into());
        }
        if self.velocity.window_s < 10 {
            return Err("antidupe.velocity.window_s must be at least 10".into());
        }
        if Path::new(&self.log).has_root()
            || self.log.contains(':')
            || self.log.split(['/', '\\']).any(|part| part == "..")
        {
            return Err("antidupe.log must be a relative path inside the server folder".into());
        }
        Ok(())
    }
}

/// Parses the antidupe section from a server TOML string.
pub fn parse_section(server_toml: &str) -> Result<Config, String> {
    #[derive(Deserialize)]
    struct Server {
        #[serde(default)]
        antidupe: Config,
    }

    let server: Server = toml::from_str(server_toml).map_err(|err| err.to_string())?;
    server.antidupe.check()?;
    Ok(server.antidupe)
}

/// The velocity configuration.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct VelocityConfig {
    /// Whether velocity tracking is enabled.
    pub enabled: bool,
    /// The window in seconds.
    pub window_s: u64,
    /// The rules.
    pub rule: Vec<VelocityRule>,
}

impl Default for VelocityConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            window_s: 600,
            rule: vec![
                VelocityRule {
                    items: [
                        "diamond",
                        "diamond_ore",
                        "deepslate_diamond_ore",
                        "ancient_debris",
                    ]
                    .map(|item| format!("minecraft:{item}"))
                    .into(),
                    per: VelocityScope::Player,
                    max: 256,
                    sources: vec![
                        MintSourceConfig::BlockBreak,
                        MintSourceConfig::MobDrop,
                        MintSourceConfig::LootChest,
                    ],
                },
                VelocityRule {
                    items: ["rail", "powered_rail", "detector_rail", "activator_rail"]
                        .map(|item| format!("minecraft:{item}"))
                        .into(),
                    per: VelocityScope::Chunk,
                    max: 512,
                    sources: vec![MintSourceConfig::BlockBreak],
                },
            ],
        }
    }
}

/// A velocity rule.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VelocityRule {
    /// The items.
    pub items: Vec<String>,
    /// The scope.
    pub per: VelocityScope,
    /// The maximum.
    pub max: u32,
    /// The sources.
    #[serde(default)]
    pub sources: Vec<MintSourceConfig>,
}

/// The scope a velocity rule applies to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VelocityScope {
    /// Per player.
    Player,
    /// Per chunk.
    Chunk,
}

macro_rules! mint_sources {
    ($($source:ident),+ $(,)?) => {
        /// A source that minted an item.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "snake_case")]
        pub enum MintSourceConfig {
            $(#[doc = concat!("Mint source: ", stringify!($source), ".")] $source,)+
            /// From a menu.
            Menu,
        }

        impl MintSourceConfig {
            pub(crate) fn matches(self, source: horizon_core::provenance::MintSource) -> bool {
                use horizon_core::provenance::MintSource;
                match self {
                    $(Self::$source => matches!(source, MintSource::$source),)+
                    Self::Menu => matches!(source, MintSource::Menu(_)),
                }
            }
        }
    };
}

mint_sources!(
    Unattributed,
    Adopted,
    Creative,
    Command,
    BlockBreak,
    Craft,
    Smelt,
    MobDrop,
    LootChest,
    Trade,
    Fishing,
    Copy,
    Mod,
);
