//! Version-specific noise, density registry and terrain-router JSON decoding.
//! Complete terrain generation remains pending.
/// Vertical anchors and their generation bounds in Java Edition 26.3.
pub mod anchor;
/// Global fluid selection and the 26.3 aquifer terrain paths.
pub mod aquifer;
/// Bamboo stalks, podzol patches and ordered cap overwrites.
pub mod bamboo;
/// Multi-noise biome resolution over an imported immutable parameter table.
pub mod biome;
/// Quart-resolution biome storage and section-atomic noise-biome filling.
pub mod biome_chunk;
mod biome_chunks;
/// Immutable biome identities and resolved holder sets for world predicates.
pub mod biome_predicate;
/// Fixed, checkerboard and End biome-source queries. Registry codecs are separate.
pub mod biome_source;
/// Biome temperature sampling and a worker-local vanilla temperature cache.
pub mod biome_temperature;
/// Registry-bound freezing and snow-placement eligibility using biome temperature.
pub mod biome_weather;
/// `BlendingData` and `Blender`: the terrain, biomes and carving of a new
pub mod blending;
/// Descending support search and three overlapping randomized block blobs.
pub mod block_blob;
/// Ordered column obstruction checks, layer truncation and provider writes.
pub mod block_column;
/// Registry-bound block-writing features and their state codec bindings.
pub mod block_feature;
/// Randomized two-layer piles, with native support checks and write flags.
pub mod block_pile;
/// Initial world-position predicates with ordered short-circuit evaluation.
pub mod block_predicate;
/// Packed-ice seeding and 200 ordered blue-ice growth attempts.
pub mod blue_ice;
/// Spawn bonus chest search, loot-table assignment and surrounding torches.
pub mod bonus_chest;
/// Exclusive bulk access to resident sections, bypassing chunk heightmap writes.
pub mod bulk_section;
/// Seeded carver paths using pinned scalar providers and shared mask geometry.
pub mod carver;
/// Apply ordered carving-mask intervals to pre-lighting terrain.
pub mod carving;
/// Underground structures expressed as features: lakes, monster rooms
pub mod cave;
/// Bounded recursive chorus generation with native connection-state refreshes.
pub mod chorus_plant;
/// The chunk shaper hook, alone in its module: a `[[native.mixin]]` copy of a replaceable
pub mod chunk_shaper;
/// Climate coordinates derived from the six terrain-router climate fields.
pub mod climate;
/// Biome-selected feature scheduling. Structure decoration is a separate stage.
pub mod decoration;
/// The order in which chunks around a player are decorated.
pub mod decoration_order;
/// Nether delta patches with ordered rims, shifted contents and cavity checks.
pub mod delta;
/// Bounded decoding of density registries into the immutable core graph.
pub mod density;
/// Circular descending replacement columns and postprocessing above each run.
pub mod disk;
/// `minecraft:speleothem_cluster` and `minecraft:large_dripstone`
pub mod dripstone;
/// End gateway structure placement and conditional block-entity configuration.
pub mod end_gateway;
/// End exit podium construction and active-portal replacement requests.
pub mod end_podium;
/// `minecraft:end_spike`: the obsidian pillars around the main End island.
pub mod end_spike;
/// Initial block-writing features. Full feature registries and block behavior
pub mod feature;
/// Immutable feature resource snapshots. Requested roots resolve named feature
pub mod feature_catalog;
/// Inline feature composition. Named holders, tags and registry reloads remain
pub mod feature_graph;
/// Resident pre-light chunks shared by modifier queries and feature mutations.
pub mod feature_region;
/// Deterministic feature ordering across biome generation steps.
pub mod feature_sort;
/// Resolved fluid holder sets bound to immutable vanilla block-state identities.
pub mod fluid_predicate;
/// `minecraft:huge_fungus` (crimson and warped fungi, natural and planted).
pub mod fungus;
/// Production noise-chunk generation for one dimension of a world preset.
pub mod generator;
mod generator_blocks;
pub(crate) mod generator_decoration;
mod generator_structures;
pub(crate) use generator_structures::tag_json;
/// Anchored scalar height distributions used by cave and canyon generation.
pub mod height_provider;
/// Vanilla `minecraft:iceberg`, with native float/double rounding and the
pub mod iceberg;
/// Configured and placed features for a live level: what vanilla block
pub mod live;
mod long_set;
/// Numeric material conditions and their column/block evaluation caches.
pub mod material_condition;
/// Eroded-badlands pillars and frozen-ocean icebergs, before chunk integration.
pub mod material_extensions;
/// Surface-stage column traversal and pre-lighting chunk writes.
pub mod material_stage;
/// Seeded terracotta bands and the material system's surface-noise queries.
pub mod material_surface;
/// Biome sources a mod registers (vanilla's `BiomeSource`), handed over once
pub mod mod_biome_sources;
/// Density function types a mod registers, handed over once at startup and looked up when density
pub mod mod_density_functions;
/// Feature types a mod registers, handed over once at startup and looked up when feature JSON
pub mod mod_features;
/// Chunk generators a mod registers (vanilla's `ChunkGenerator`), handed over
pub mod mod_generators;
/// Ore placement with ordered replacement rules and air-exposure checks.
pub mod ore_feature;
/// A world's data packs over the prepared worldgen bundles.
pub mod overrides;
/// Placement modifiers that depend on random state and generation bounds.
pub mod placement;
/// 26.3 projection-style features: `minecraft:projected_random_patchy_square`
pub mod projected;
/// Block-identity replacement in clipped Manhattan shells around a ground target.
pub mod replace_blobs;
/// `minecraft:root_system`: a nested tree on a rooted-dirt column with
pub mod root_system;
/// The eight terrain-router fields used by Java Edition 26.3.
pub mod router;
/// Registry-bound replacement predicates with ordered short-circuit evaluation.
pub mod rule_test;
/// `minecraft:sculk_patch`: the world-generation SculkSpreader with sculk,
pub mod sculk;
/// Vertical terrain bounds used by Java Edition 26.3.
pub mod settings;
/// Native simple-block feature selection, survival and ordered placement.
pub mod simple_block;
/// Freeze exposed water and place snow across a 16-by-16 feature footprint.
pub mod snow_freeze;
/// NoiseSpawnFinder: where a new world's spawn search starts.
pub mod spawn_finder;
/// Small pointed formations, base patches and contained-water placement.
pub mod speleothem;
/// Randomized tapered spikes, mirrored lower layers and discontinuous roots.
pub mod spike;
/// Spring cavity checks, fluid block placement and immediate scheduled ticks.
pub mod spring;
/// Initial block-state providers, bound to immutable block and tag identities.
pub mod state_provider;
/// Structure templates, processors and placement shared by template features
pub mod structure;
/// Structure placement on a terrain that isn't the noise generator's.
pub mod structure_terrain;
/// Version-pinned tag codecs, resource-stack merging and dependency resolution.
pub mod tags;
/// Noise-stage chunk filling. Material rules, structures and chunk lifecycle are
pub mod terrain;
/// Vanilla 26.3 `minecraft:tree` and `minecraft:fallen_tree` features: trunk,
pub mod tree;
pub(crate) mod tree_blocks;
/// Water-column floor scans and randomized magma replacement in occluded cells.
pub mod underwater_magma;
/// Scalar distributions used by cave/canyon definitions. Gaussian providers
pub mod value_provider;
/// Vegetation and cave-decoration features: vegetation patches (plain and
pub mod vegetation;
/// One vine attachment in native direction priority order.
pub mod vines;
/// Weighted choices with vanilla draw consumption and ordered entries.
pub mod weighted;
/// Horizontal generation write-zone predicate from the pinned chunk step.
pub mod write_zone;
use horizon_core::noise::{NoiseBuildError, NormalNoise, Normalization};
use serde_json::value::RawValue;
use std::collections::BTreeMap;

#[derive(Debug)]
/// Why world generation data could not be decoded.
pub enum DecodeError {
    /// Malformed JSON.
    Json(serde_json::Error),
    /// An invalid field, named.
    Field(&'static str),
    /// A noise could not be built.
    Noise(NoiseBuildError),
    /// A density graph failed to compile.
    Graph(horizon_core::density::graph::CompileError),
    /// Density sampling failed.
    Sample(horizon_core::density::SampleError),
    /// A registry lookup failed.
    Registry(String),
}
impl std::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Json(error) => error.fmt(f),
            Self::Field(field) => write!(f, "invalid world generation field: {field}"),
            Self::Noise(error) => error.fmt(f),
            Self::Graph(error) => error.fmt(f),
            Self::Sample(error) => error.fmt(f),
            Self::Registry(error) => f.write_str(error),
        }
    }
}
impl std::error::Error for DecodeError {}
impl From<serde_json::Error> for DecodeError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}
impl From<NoiseBuildError> for DecodeError {
    fn from(value: NoiseBuildError) -> Self {
        Self::Noise(value)
    }
}

impl From<horizon_core::density::graph::CompileError> for DecodeError {
    fn from(value: horizon_core::density::graph::CompileError) -> Self {
        Self::Graph(value)
    }
}

impl From<horizon_core::density::SampleError> for DecodeError {
    fn from(value: horizon_core::density::SampleError) -> Self {
        Self::Sample(value)
    }
}

type Object = BTreeMap<String, Box<RawValue>>;
fn optional<'a>(object: &'a Object, name: &str) -> Option<&'a RawValue> {
    object
        .get(name)
        .map(AsRef::as_ref)
        .filter(|raw| raw.get() != "null")
}
fn required<'a>(object: &'a Object, name: &'static str) -> Result<&'a RawValue, DecodeError> {
    optional(object, name).ok_or(DecodeError::Field(name))
}
fn number_text(raw: &RawValue) -> Result<&str, DecodeError> {
    let text = raw.get();
    if text.starts_with('-') || text.starts_with(|c: char| c.is_ascii_digit()) {
        Ok(text)
    } else {
        Err(DecodeError::Field("number"))
    }
}
fn double(raw: &RawValue) -> Result<f64, DecodeError> {
    number_text(raw)?
        .parse()
        .map_err(|_| DecodeError::Field("number"))
}

// Gson's lazily parsed numbers use BigDecimal.intValue for decimal/exponent
// forms: truncate toward zero, then retain the low 32 bits. Converting through
// f64 would both round large integers and saturate rather than wrap.
fn integer(raw: &RawValue) -> Result<i32, DecodeError> {
    let text = number_text(raw)?;
    let negative = text.starts_with('-');
    let text = text.strip_prefix('-').unwrap_or(text);
    let (mantissa, exponent) = match text.split_once(['e', 'E']) {
        Some((mantissa, exponent)) => (
            mantissa,
            exponent
                .parse::<i32>()
                .map_err(|_| DecodeError::Field("integer exponent"))? as i64,
        ),
        None => (text, 0),
    };
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let digits = whole.bytes().chain(fraction.bytes());
    let length = whole.len() as i64 + exponent;
    if length <= 0 {
        return Ok(0);
    }
    let available = whole.len() as i64 + fraction.len() as i64;
    let zeroes = (length - available).max(0);
    if zeroes >= 32 {
        return Ok(0);
    }
    let mut result = 0u32;
    for digit in digits.take(length as usize) {
        result = result
            .wrapping_mul(10)
            .wrapping_add(u32::from(digit - b'0'));
    }
    for _ in 0..zeroes {
        result = result.wrapping_mul(10);
    }
    Ok(if negative {
        result.wrapping_neg()
    } else {
        result
    } as i32)
}
fn int_range(raw: &RawValue, name: &'static str, low: i32, high: i32) -> Result<i32, DecodeError> {
    let value = integer(raw)?;
    if (low..=high).contains(&value) {
        Ok(value)
    } else {
        Err(DecodeError::Field(name))
    }
}
fn double_range(
    raw: &RawValue,
    name: &'static str,
    low: f64,
    high: f64,
) -> Result<f64, DecodeError> {
    let value = double(raw)?;
    if value.total_cmp(&low).is_ge() && value.total_cmp(&high).is_le() {
        Ok(value)
    } else {
        Err(DecodeError::Field(name))
    }
}

/// Decode Java Edition 26.3's direct normal-noise parameters from strict JSON.
/// Numeric tokens retain their decimal text; all rounding occurs at the target
/// numeric width. Unknown object fields are ignored, as in vanilla's codec.
pub fn decode_noise(json: &str) -> Result<NormalNoise, DecodeError> {
    let object: Object = serde_json::from_str(json)?;
    let base = int_range(required(&object, "base_octave")?, "base_octave", -32, 32)?;
    let count = optional(&object, "octave_count")
        .map(|raw| int_range(raw, "octave_count", 1, 32))
        .transpose()?
        .unwrap_or(1);
    let amplitude = optional(&object, "base_amplitude")
        .map(|raw| double_range(raw, "base_amplitude", 1e-5f32 as f64, 1e6))
        .transpose()?
        .unwrap_or(1.0);
    let normalize = match optional(&object, "normalize") {
        None => Normalization::Enabled,
        Some(raw) => match raw.get() {
            "true" => Normalization::Enabled,
            "false" => Normalization::Disabled,
            text if text.starts_with('"') && serde_json::from_str::<String>(text)? == "legacy" => {
                Normalization::Legacy
            }
            _ => return Err(DecodeError::Field("normalize")),
        },
    };
    let modifiers: Vec<Box<RawValue>> = optional(&object, "amplitude_modifiers")
        .map(|raw| serde_json::from_str(raw.get()))
        .transpose()?
        .unwrap_or_default();
    if modifiers.len() > 32 || (!modifiers.is_empty() && modifiers.len() != count as usize) {
        return Err(DecodeError::Field("amplitude_modifiers"));
    }
    let mut builder = NormalNoise::builder();
    builder
        .set_base_octave(base)
        .set_base_amplitude(amplitude)
        .set_normalization(normalize);
    builder.set_octave_count(count)?;
    for (index, modifier) in modifiers.iter().enumerate() {
        builder.set_amplitude_modifier(
            index as i32,
            double_range(modifier, "amplitude_modifiers", 0.0, 1e6)?,
        )?;
    }
    Ok(builder.build()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decimal_integers_wrap_without_floating_point_conversion() {
        for (text, expected) in [
            ("4294967295", -1),
            ("4294967296.5", 0),
            ("-4294967297.9", -1),
            ("1.9999999999999999999", 1),
            ("12e1", 120),
            ("123e-1", 12),
            ("-123e-3", 0),
            ("123e99", 0),
        ] {
            let raw: Box<RawValue> = serde_json::from_str(text).unwrap();
            assert_eq!(integer(&raw).unwrap(), expected, "{text}");
        }
    }
    #[test]
    fn a_muted_octave_decodes_to_a_silent_noise() {
        let noise = decode_noise(r#"{"base_octave":0,"amplitude_modifiers":[0.0]}"#).unwrap();
        assert!(noise.octaves().is_empty());
        assert_eq!(noise.normalization_factor(), 0.0);
        assert_eq!(noise.range(), [0.0, 0.0]);
    }
    #[test]
    fn codec_defaults_and_empty_modifiers_match_explicit_parameters() {
        let a = decode_noise(r#"{"base_octave":-7}"#).unwrap();
        let b = decode_noise(r#"{"base_octave":-7,"base_amplitude":1,"octave_count":1,"normalize":true,"amplitude_modifiers":[],"unknown":42}"#).unwrap();
        assert_eq!(a.range(), b.range());
        assert_eq!(a.normalization_factor(), b.normalization_factor());
        assert_eq!(a.octaves().len(), b.octaves().len());
        assert!(decode_noise(r#"{"base_octave":-7,"octave_count":0}"#).is_err());
        assert!(decode_noise(r#"{"base_octave":-7,"normalize":0}"#).is_err());
        assert!(decode_noise(r#"{"base_octave":-7,"amplitude_modifiers":[-0]}"#).is_err());
        assert!(decode_noise(r#"{"base_octave":-7,"amplitude_modifiers":[-0.0]}"#).is_err());
        assert!(
            decode_noise(r#"{"base_octave":-7,"octave_count":2,"amplitude_modifiers":[1]}"#)
                .is_err()
        );
    }
}
