//! Version-checked damage definitions/tags and ordinary source identity queries.
//! Catalogs are immutable snapshots; runtime registry reload and wire IDs remain
//! separate from these local definition indices.
use crate::{
    DATA_VERSION,
    compression::invalid,
    worldgen::tags::{TagDefinitions, identifier},
};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    io,
};
mod resources;
pub use resources::{resource_files, resource_tags};
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
/// An index into the damage-type catalog.
pub struct DamageTypeId(usize);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// How difficulty scales a damage type's amount.
pub enum Scaling {
    /// Never.
    Never,
    /// When a living non-player caused it.
    LivingNonPlayer,
    /// Always.
    Always,
}
impl Scaling {
    /// Its saved name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Never => "never",
            Self::LivingNonPlayer => "when_caused_by_living_non_player",
            Self::Always => "always",
        }
    }
}
#[derive(Clone, Debug)]
/// One damage type's definition.
pub struct Definition {
    /// Its id.
    pub name: String,
    /// Its message's translation key.
    pub message_id: String,
    /// The exhaustion it costs.
    pub exhaustion: f32,
    /// How difficulty scales it.
    pub scaling: Scaling,
    /// Its effects, as the saved string.
    pub effects: String,
    /// How its death message is chosen.
    pub death_message_type: String,
}
#[derive(Clone, Debug)]
/// Every damage type and tag.
pub struct Catalog {
    definitions: Vec<Definition>,
    ids: BTreeMap<String, DamageTypeId>,
    tags: BTreeMap<String, BTreeSet<DamageTypeId>>,
}
fn string(v: &Value) -> io::Result<&str> {
    v.as_str()
        .ok_or_else(|| invalid("expected damage catalog string"))
}
impl Catalog {
    /// Imports native decoded definitions and resolves raw tag resources with
    /// the shared tag implementation. No data-pack or network IDs are invented.
    pub fn from_json(v: &Value, resources: &Value) -> io::Result<Self> {
        if v["data_version"].as_i64() != Some(i64::from(DATA_VERSION)) {
            return Err(invalid("damage catalog data version mismatch"));
        }
        let mut definitions = Vec::new();
        let mut ids = BTreeMap::new();
        for d in v["types"]
            .as_array()
            .ok_or_else(|| invalid("missing damage definitions"))?
        {
            let name = string(&d["id"])?;
            if identifier(name).map_err(|e| invalid(e.to_string()))? != name
                || ids
                    .insert(name.into(), DamageTypeId(definitions.len()))
                    .is_some()
            {
                return Err(invalid("noncanonical or duplicate damage type"));
            }
            let bits = string(&d["exhaustion"])?;
            if bits.len() != 8 {
                return Err(invalid("expected damage exhaustion float bits"));
            }
            let exhaustion =
                f32::from_bits(u32::from_str_radix(bits, 16).map_err(|e| invalid(e.to_string()))?);
            let scaling = match string(&d["scaling"])? {
                "never" => Scaling::Never,
                "when_caused_by_living_non_player" => Scaling::LivingNonPlayer,
                "always" => Scaling::Always,
                _ => return Err(invalid("unknown damage scaling")),
            };
            let effects = string(&d["effects"])?;
            if ![
                "hurt", "thorns", "drowning", "burning", "poking", "freezing",
            ]
            .contains(&effects)
            {
                return Err(invalid("unknown damage effects"));
            }
            let death = string(&d["death_message_type"])?;
            if !["default", "fall_variants", "intentional_game_design"].contains(&death) {
                return Err(invalid("unknown death message type"));
            }
            definitions.push(Definition {
                name: name.into(),
                message_id: string(&d["message_id"])?.into(),
                exhaustion,
                scaling,
                effects: effects.into(),
                death_message_type: death.into(),
            });
        }
        let mut tags = TagDefinitions::default();
        for (id, json) in resources
            .as_object()
            .ok_or_else(|| invalid("expected damage tag resources"))?
        {
            tags.apply_json(id, "vanilla", string(json)?)
                .map_err(|e| invalid(e.to_string()))?;
        }
        let tags = tags
            .build(|id, _| ids.get(id).copied())
            .map_err(|e| invalid(e.to_string()))?;
        if !tags.missing.is_empty() {
            return Err(invalid("unresolved required damage tag references"));
        }
        Ok(Self {
            definitions,
            ids,
            tags: tags
                .tags
                .into_iter()
                .map(|(id, v)| (id, v.into_iter().collect()))
                .collect(),
        })
    }
    /// The id of a name.
    pub fn id(&self, name: &str) -> Option<DamageTypeId> {
        self.ids.get(name).copied()
    }
    /// A definition, by id.
    pub fn definition(&self, id: DamageTypeId) -> Option<&Definition> {
        let definition = self.definitions.get(id.0)?;
        (self.ids.get(&definition.name) == Some(&id)).then_some(definition)
    }
    /// Every entry.
    pub fn entries(&self) -> impl Iterator<Item = (DamageTypeId, &Definition)> {
        self.definitions.iter().enumerate().filter_map(|(i, d)| {
            let id = DamageTypeId(i);
            (self.ids.get(&d.name) == Some(&id)).then_some((id, d))
        })
    }
    /// Its tag names.
    pub fn tags(&self) -> impl Iterator<Item = &str> {
        self.tags.keys().map(String::as_str)
    }
    /// Whether a type is in a tag.
    pub fn in_tag(&self, id: DamageTypeId, tag: &str) -> bool {
        self.tags.get(tag).is_some_and(|v| v.contains(&id))
    }
    /// A source of a type, with its entities.
    pub fn source<E: Copy + Eq>(
        &self,
        id: DamageTypeId,
        direct: Option<E>,
        causing: Option<E>,
        position: Option<[f64; 3]>,
    ) -> Option<DamageSource<'_, E>> {
        self.definition(id)?;
        Some(DamageSource {
            catalog: self,
            id,
            direct,
            causing,
            position,
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// What kind of entity a source involves.
pub enum EntityKind {
    /// Something else.
    Other,
    /// A living one.
    Living,
    /// A player.
    Player,
}
/// What damage sources ask of the world.
pub trait SourceWorld {
    /// Its error.
    type Error;
    /// An entity handle.
    type Entity: Copy + Eq;
    /// What it holds.
    type Weapon;
    /// An entity's kind.
    fn kind(&self, entity: Self::Entity) -> EntityKind;
    /// What it holds.
    fn weapon(&mut self, entity: Self::Entity) -> Result<Option<Self::Weapon>, Self::Error>;
    /// Where it is.
    fn position(&mut self, entity: Self::Entity) -> Result<[f64; 3], Self::Error>;
    /// Virtual getEntity dispatch is used by the creative-source predicate;
    /// difficulty scaling deliberately reads the stored causing entity instead.
    fn causing_entity(
        &mut self,
        stored: Option<Self::Entity>,
    ) -> Result<Option<Self::Entity>, Self::Error>;
    /// Whether a player is creative.
    fn instabuild(&mut self, player: Self::Entity) -> Result<bool, Self::Error>;
}
#[derive(Clone, Copy, Debug)]
/// One hit's source: its type and the entities behind it.
pub struct DamageSource<'a, E> {
    catalog: &'a Catalog,
    id: DamageTypeId,
    direct: Option<E>,
    causing: Option<E>,
    position: Option<[f64; 3]>,
}
impl<E: Copy + Eq> DamageSource<'_, E> {
    /// Its type's definition.
    pub fn definition(&self) -> &Definition {
        &self.catalog.definitions[self.id.0]
    }
    /// Its type id.
    pub fn type_id(&self) -> DamageTypeId {
        self.id
    }
    /// Whether it is of a named type.
    pub fn is_type(&self, name: &str) -> bool {
        self.definition().name == name
    }
    /// Whether its type is in a tag.
    pub fn in_tag(&self, tag: &str) -> bool {
        self.catalog.in_tag(self.id, tag)
    }
    /// Whether it bypasses a reduction.
    pub fn bypasses(&self, kind: crate::damage_reduction::Bypass) -> bool {
        use crate::damage_reduction::Bypass;
        self.in_tag(match kind {
            Bypass::Armor => "minecraft:bypasses_armor",
            Bypass::Effects => "minecraft:bypasses_effects",
            Bypass::Resistance => "minecraft:bypasses_resistance",
            Bypass::Enchantments => "minecraft:bypasses_enchantments",
        })
    }
    /// Whether it carries a hurt tag.
    pub fn hurt_tag(&self, tag: crate::living_hurt::HurtTag) -> bool {
        use crate::living_hurt::HurtTag;
        self.in_tag(match tag {
            HurtTag::Fire => "minecraft:is_fire",
            HurtTag::Freezing => "minecraft:is_freezing",
            HurtTag::DamagesHelmet => "minecraft:damages_helmet",
            HurtTag::BypassesCooldown => "minecraft:bypasses_cooldown",
            HurtTag::NoImpact => "minecraft:no_impact",
            HurtTag::NoKnockback => "minecraft:no_knockback",
        })
    }
    /// Whether it carries an immunity tag.
    pub fn immunity_tag(&self, tag: crate::damage_immunity::ImmunityTag) -> bool {
        use crate::damage_immunity::ImmunityTag;
        self.in_tag(match tag {
            ImmunityTag::BypassesInvulnerability => "minecraft:bypasses_invulnerability",
            ImmunityTag::Fire => "minecraft:is_fire",
            ImmunityTag::Fall => "minecraft:is_fall",
            ImmunityTag::Drowning => "minecraft:is_drowning",
            ImmunityTag::Freezing => "minecraft:is_freezing",
        })
    }
    /// The entity directly responsible.
    pub fn direct_entity(&self) -> Option<E> {
        self.direct
    }
    /// The one that caused it.
    pub fn causing_entity(&self) -> Option<E> {
        self.causing
    }
    /// Whether it came directly from its entity.
    pub fn is_direct(&self) -> bool {
        self.direct == self.causing
    }
    /// Where it happened, if known.
    pub fn position_raw(&self) -> Option<[f64; 3]> {
        self.position
    }
    /// The exhaustion it costs.
    pub fn food_exhaustion(&self) -> f32 {
        self.definition().exhaustion
    }
    /// Whether its amount scales with difficulty.
    pub fn scales_with_difficulty<W: SourceWorld<Entity = E>>(&self, w: &W) -> bool {
        match self.definition().scaling {
            Scaling::Never => false,
            Scaling::Always => true,
            Scaling::LivingNonPlayer => self
                .causing
                .is_some_and(|e| w.kind(e) == EntityKind::Living),
        }
    }
    /// The weapon behind it, if any.
    pub fn weapon<W: SourceWorld<Entity = E>>(
        &self,
        w: &mut W,
    ) -> Result<Option<W::Weapon>, W::Error> {
        match self.direct {
            Some(e) => w.weapon(e),
            None => Ok(None),
        }
    }
    /// Where it happened, from its entity if needed.
    pub fn position<W: SourceWorld<Entity = E>>(
        &self,
        w: &mut W,
    ) -> Result<Option<[f64; 3]>, W::Error> {
        if let Some(p) = self.position {
            return Ok(Some(p));
        }
        match self.direct {
            Some(e) => w.position(e).map(Some),
            None => Ok(None),
        }
    }
    /// Whether a creative player caused it.
    pub fn creative_player<W: SourceWorld<Entity = E>>(&self, w: &mut W) -> Result<bool, W::Error> {
        match w.causing_entity(self.causing)? {
            Some(e) if w.kind(e) == EntityKind::Player => w.instabuild(e),
            _ => Ok(false),
        }
    }
}
