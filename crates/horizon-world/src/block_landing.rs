//! Registered block landing/bounce reactions and their ordered world effects.
use crate::{
    block_entity_push::{BlockPushError, BlockPushWorld, push_entities_up},
    compression::invalid,
    movement_properties::MovementProperties,
    registry::BlockStateId,
};
use horizon_core::position::BlockPos;
use std::{collections::BTreeMap, fmt, io};
#[derive(Clone, Debug)]
/// How a block changes a fall.
pub enum FallDefinition {
    /// As usual.
    Default,
    /// Hay, which softens it.
    Hay,
    /// Honey, which slides.
    Honey {
        /// The sound's volume.
        volume: f32,
        /// Its pitch.
        pitch: f32,
    },
    /// Slime, which bounces.
    Slime,
    /// Powder snow, which cushions.
    PowderSnow,
    /// Pointed dripstone, which hurts.
    PointedDripstone,
    /// Farmland, which tramples.
    Farmland {
        /// The block it becomes.
        base_block: String,
    },
    /// A turtle egg, which cracks.
    TurtleEgg,
}
#[derive(Clone, Debug)]
/// What landing on a block does.
pub struct LandingDefinition {
    /// How it changes the fall.
    pub fall: FallDefinition,
    /// Whether a shelf mushroom bounces.
    pub shelf_mushroom_bounce: bool,
}
#[derive(Clone, Copy, Debug)]
enum Rule {
    Default,
    Hay,
    Honey { volume: f32, pitch: f32 },
    Slime,
    PowderSnow,
    DripstoneTip,
    Farmland { base: BlockStateId },
    TurtleEgg { remaining: Option<BlockStateId> },
}
#[derive(Clone, Copy, Debug)]
struct State {
    rule: Rule,
    reduction: f32,
    shelf_mushroom_bounce: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// What kind of entity landed.
pub enum LandingEntityKind {
    /// Anything else.
    Other,
    /// A living entity.
    Living,
    /// A player.
    Player,
    /// A zombie.
    Zombie,
    /// A turtle.
    Turtle,
    /// A bat.
    Bat,
    /// An item.
    Item,
    /// Primed TNT.
    PrimedTnt,
}
impl LandingEntityKind {
    fn living(self) -> bool {
        matches!(
            self,
            Self::Living | Self::Player | Self::Zombie | Self::Turtle | Self::Bat
        )
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// The sounds landing makes.
pub enum LandingSound {
    /// Sliding on honey.
    HoneySlide,
    /// Falling onto honey.
    HoneyFall,
    /// A turtle egg breaking.
    TurtleEggBreak,
    /// A shelf mushroom bounce.
    ShelfMushroomBounce,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// What landing damages as.
pub enum LandingDamage {
    /// The fall.
    Fall,
    /// A stalagmite.
    Stalagmite,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Who owns a damage source.
pub enum DamageSourceOwner {
    /// An entity.
    Entity,
    /// The level.
    Level,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// What landing reports to the caller.
pub enum LandingEvent {
    /// A block changed.
    BlockChange,
    /// A block was destroyed.
    BlockDestroy,
}

/// World hooks needed to resolve an entity landing on a block.
pub trait BlockLandingWorld: BlockPushWorld {
    /// The damage source type.
    type DamageSource: Copy;
    /// A sound id.
    type Sound: Copy;
    /// Whether this is the server level.
    fn is_server_level(&self) -> bool;
    /// Whether this side is the client.
    fn is_client_side(&mut self) -> Result<bool, Self::Error>;
    /// A random float.
    fn random_float(&mut self) -> Result<f32, Self::Error>;
    /// A random int below a bound.
    fn random_int(&mut self, bound: i32) -> Result<i32, Self::Error>;
    /// Whether a position is spawn-protected.
    fn under_spawn_protection(&mut self, position: BlockPos) -> Result<bool, Self::Error>;
    /// Whether mobs may change blocks.
    fn mob_griefing(&mut self) -> Result<bool, Self::Error>;
    /// The falling entity's width and height.
    fn entity_dimensions(&self) -> (f32, f32);
    /// Whether farmland trampling is cancelled.
    fn cancel_farmland_trample(
        &mut self,
        _position: BlockPos,
        _state: BlockStateId,
        _distance: f64,
    ) -> bool {
        false
    }
    /// Whether `state`'s template must not change it here: the block belongs to a mod that is
    /// off ([`crate::level::LevelAccess::template_suppressed`]). The landing entity is still hurt.
    fn template_suppressed(&self, _state: BlockStateId) -> bool {
        false
    }
    /// Whether bouncing is suppressed.
    fn suppressing_bounce(&mut self) -> Result<bool, Self::Error>;
    /// The source for a landing damage.
    fn damage_source(
        &mut self,
        owner: DamageSourceOwner,
        kind: LandingDamage,
    ) -> Result<Self::DamageSource, Self::Error>;
    /// Applies fall damage, returning whether it was dealt.
    fn cause_fall_damage(
        &mut self,
        distance: f64,
        multiplier: f32,
        source: Self::DamageSource,
    ) -> Result<bool, Self::Error>;
    /// Resolves a known landing sound to a sound id.
    fn known_sound(&self, sound: LandingSound) -> Self::Sound;
    /// The fall sound for a living entity, large or small.
    fn living_fall_sound(&mut self, big: bool) -> Result<Self::Sound, Self::Error>;
    /// Plays a sound at the entity's position.
    fn entity_sound(
        &mut self,
        sound: Self::Sound,
        volume: f32,
        pitch: f32,
    ) -> Result<(), Self::Error>;
    /// Sound source BLOCKS, with no excluded/source entity.
    fn block_sound(
        &mut self,
        position: BlockPos,
        sound: Self::Sound,
        volume: f32,
        pitch: f32,
    ) -> Result<(), Self::Error>;
    /// Broadcasts an entity event to nearby clients.
    fn broadcast_entity_event(&mut self, event: u8) -> Result<(), Self::Error>;
    /// Destroys a block, optionally dropping its items.
    fn destroy_block(&mut self, position: BlockPos, drops: bool) -> Result<bool, Self::Error>;
    /// Sets a block state with the given update flags.
    fn set_block(
        &mut self,
        position: BlockPos,
        state: BlockStateId,
        flags: u32,
    ) -> Result<bool, Self::Error>;
    /// Fires a block event at a position.
    fn block_event(
        &mut self,
        event: LandingEvent,
        position: BlockPos,
        state: BlockStateId,
        with_entity: bool,
    ) -> Result<(), Self::Error>;
    /// Fires a level event at a position.
    fn level_event(&mut self, event: i32, position: BlockPos, data: i32)
    -> Result<(), Self::Error>;
}
#[derive(Debug)]
/// Why a landing failed.
pub enum LandingError<E> {
    /// The registry data failed.
    Data(io::Error),
    /// The world failed.
    World(E),
    /// Pushing the entity failed.
    Push(BlockPushError<E>),
}
impl<E: fmt::Display> fmt::Display for LandingError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Data(e) => e.fmt(f),
            Self::World(e) => e.fmt(f),
            Self::Push(e) => e.fmt(f),
        }
    }
}
impl<E: std::error::Error + 'static> std::error::Error for LandingError<E> {}
/// Landing behavior for every block state.
pub struct BlockLandingRegistry {
    states: Vec<State>,
}
impl BlockLandingRegistry {
    /// From movement properties and the loaded definitions.
    pub fn new(
        properties: &MovementProperties<'_>,
        definitions: &BTreeMap<String, LandingDefinition>,
    ) -> io::Result<Self> {
        let registry = properties.registry();
        if definitions
            .keys()
            .any(|name| registry.default_state(name).is_none())
        {
            return Err(invalid("unknown landing definition"));
        }
        let mut states = Vec::with_capacity(registry.len());
        for index in 0..registry.len() {
            let id = BlockStateId(index as u32);
            let state = registry.state(id).unwrap();
            let definition = definitions
                .get(&state.name)
                .ok_or_else(|| invalid("missing landing definition"))?;
            let rule = match &definition.fall {
                FallDefinition::Default => Rule::Default,
                FallDefinition::Hay => Rule::Hay,
                FallDefinition::Honey { volume, pitch } => Rule::Honey {
                    volume: *volume,
                    pitch: *pitch,
                },
                FallDefinition::Slime => Rule::Slime,
                FallDefinition::PowderSnow => Rule::PowderSnow,
                FallDefinition::PointedDripstone => {
                    let direction = state
                        .properties
                        .get("vertical_direction")
                        .map(String::as_str);
                    let thickness = state.properties.get("thickness").map(String::as_str);
                    if !matches!(direction, Some("up" | "down"))
                        || !matches!(
                            thickness,
                            Some("tip" | "tip_merge" | "frustum" | "middle" | "base")
                        )
                    {
                        return Err(invalid("invalid landing dripstone state"));
                    }
                    if direction == Some("up") && thickness == Some("tip") {
                        Rule::DripstoneTip
                    } else {
                        Rule::Default
                    }
                }
                FallDefinition::Farmland { base_block } => Rule::Farmland {
                    base: registry
                        .default_state(base_block)
                        .ok_or_else(|| invalid("unknown farmland base block"))?,
                },
                FallDefinition::TurtleEgg => {
                    let eggs = state
                        .properties
                        .get("eggs")
                        .and_then(|s| s.parse::<i32>().ok())
                        .filter(|v| (1..=4).contains(v))
                        .ok_or_else(|| invalid("invalid landing egg count"))?;
                    let remaining = if eggs == 1 {
                        None
                    } else {
                        let mut next = state.clone();
                        next.properties
                            .insert("eggs".into(), (eggs - 1).to_string());
                        Some(
                            registry
                                .id(&next)
                                .ok_or_else(|| invalid("missing decremented egg state"))?,
                        )
                    };
                    Rule::TurtleEgg { remaining }
                }
            };
            states.push(State {
                rule,
                reduction: properties.coefficients(id)?.fall_distance_reduction,
                shelf_mushroom_bounce: definition.shelf_mushroom_bounce,
            });
        }
        Ok(Self { states })
    }
    fn state<E>(&self, id: BlockStateId) -> Result<State, LandingError<E>> {
        self.states
            .get(id.0 as usize)
            .copied()
            .ok_or_else(|| LandingError::Data(invalid("landing state outside registry")))
    }
    /// The bounce of landing on a block.
    pub fn bounce_on<W: BlockLandingWorld>(
        &self,
        world: &mut W,
        state: BlockStateId,
        position: BlockPos,
        entity: LandingEntityKind,
    ) -> Result<(), LandingError<W::Error>> {
        if self.state(state)?.shelf_mushroom_bounce
            && !matches!(
                entity,
                LandingEntityKind::Item | LandingEntityKind::PrimedTnt
            )
        {
            let sound = world.known_sound(LandingSound::ShelfMushroomBounce);
            world
                .block_sound(position, sound, 1.0, 1.0)
                .map_err(LandingError::World)?;
        }
        Ok(())
    }
    /// `TurtleEggBlock.stepOn`: a step that is not careful breaks an egg one
    /// time in 100.
    pub fn step_on<W: BlockLandingWorld>(
        &self,
        world: &mut W,
        state: BlockStateId,
        position: BlockPos,
        entity: LandingEntityKind,
    ) -> Result<(), LandingError<W::Error>> {
        if let Rule::TurtleEgg { remaining } = self.state(state)?.rule {
            self.destroy_egg(world, remaining, state, position, entity, 100)?;
        }
        Ok(())
    }
    /// `TurtleEggBlock.destroyEgg`: one egg breaks with chance 1 in `randomness`.
    fn destroy_egg<W: BlockLandingWorld>(
        &self,
        world: &mut W,
        remaining: Option<BlockStateId>,
        state: BlockStateId,
        position: BlockPos,
        entity: LandingEntityKind,
        randomness: i32,
    ) -> Result<(), LandingError<W::Error>> {
        if !world.is_server_level()
            || matches!(entity, LandingEntityKind::Turtle | LandingEntityKind::Bat)
            || world.template_suppressed(state)
        {
            return Ok(());
        }
        let allowed = if entity == LandingEntityKind::Player {
            !world
                .under_spawn_protection(position)
                .map_err(LandingError::World)?
        } else {
            entity.living() && world.mob_griefing().map_err(LandingError::World)?
        };
        if allowed && world.random_int(randomness).map_err(LandingError::World)? == 0 {
            let sound = world.known_sound(LandingSound::TurtleEggBreak);
            let pitch = 0.9f32 + world.random_float().map_err(LandingError::World)? * 0.2f32;
            world
                .block_sound(position, sound, 0.7, pitch)
                .map_err(LandingError::World)?;
            if let Some(next) = remaining {
                world
                    .set_block(position, next, 2)
                    .map_err(LandingError::World)?;
                world
                    .block_event(LandingEvent::BlockDestroy, position, state, false)
                    .map_err(LandingError::World)?;
                world
                    .level_event(2001, position, state.0 as i32)
                    .map_err(LandingError::World)?;
            } else {
                world
                    .destroy_block(position, false)
                    .map_err(LandingError::World)?;
            }
        }
        Ok(())
    }
    /// The fall damage and destruction of landing on one.
    pub fn fall_on<W: BlockLandingWorld>(
        &self,
        world: &mut W,
        state: BlockStateId,
        position: BlockPos,
        entity: LandingEntityKind,
        distance: f64,
    ) -> Result<(), LandingError<W::Error>> {
        let data = self.state(state)?;
        match data.rule {
            Rule::Default => {}
            Rule::Hay => {
                cause(
                    world,
                    DamageSourceOwner::Level,
                    LandingDamage::Fall,
                    distance,
                    0.2,
                )?;
                return Ok(());
            }
            Rule::Honey { volume, pitch } => {
                let sound = world.known_sound(LandingSound::HoneySlide);
                world
                    .entity_sound(sound, 1.0, 1.0)
                    .map_err(LandingError::World)?;
                if !world.is_client_side().map_err(LandingError::World)? {
                    world
                        .broadcast_entity_event(54)
                        .map_err(LandingError::World)?;
                }
                if cause(
                    world,
                    DamageSourceOwner::Level,
                    LandingDamage::Fall,
                    distance,
                    0.2,
                )? {
                    let sound = world.known_sound(LandingSound::HoneyFall);
                    world
                        .entity_sound(sound, volume * 0.5, pitch * 0.75)
                        .map_err(LandingError::World)?;
                }
                return Ok(());
            }
            Rule::Slime => {
                if !world.suppressing_bounce().map_err(LandingError::World)? {
                    cause(
                        world,
                        DamageSourceOwner::Level,
                        LandingDamage::Fall,
                        distance,
                        0.0,
                    )?;
                }
                return Ok(());
            }
            Rule::PowderSnow => {
                if (distance >= 4.0 || distance.is_nan()) && entity.living() {
                    let sound = world
                        .living_fall_sound(distance >= 7.0 || distance.is_nan())
                        .map_err(LandingError::World)?;
                    world
                        .entity_sound(sound, 1.0, 1.0)
                        .map_err(LandingError::World)?;
                }
                return Ok(());
            }
            Rule::DripstoneTip => {
                cause(
                    world,
                    DamageSourceOwner::Level,
                    LandingDamage::Stalagmite,
                    distance + 2.5,
                    2.0,
                )?;
                return Ok(());
            }
            Rule::Farmland { base } => {
                if world.is_server_level()
                    && f64::from(world.random_float().map_err(LandingError::World)?)
                        < distance - 0.5
                    && entity.living()
                {
                    let allowed = if entity == LandingEntityKind::Player {
                        !world
                            .under_spawn_protection(position)
                            .map_err(LandingError::World)?
                    } else {
                        world.mob_griefing().map_err(LandingError::World)?
                    };
                    if allowed {
                        let (width, height) = world.entity_dimensions();
                        if width * width * height > 0.512f32
                            && !world.cancel_farmland_trample(position, state, distance)
                            && !world.template_suppressed(state)
                        {
                            let next = push_entities_up(world, state, base, position)
                                .map_err(LandingError::Push)?;
                            world
                                .set_block(position, next, 3)
                                .map_err(LandingError::World)?;
                            world
                                .block_event(LandingEvent::BlockChange, position, next, true)
                                .map_err(LandingError::World)?;
                        }
                    }
                }
            }
            Rule::TurtleEgg { remaining } => {
                if entity != LandingEntityKind::Zombie {
                    self.destroy_egg(world, remaining, state, position, entity, 3)?;
                }
            }
        }
        cause(
            world,
            DamageSourceOwner::Entity,
            LandingDamage::Fall,
            distance * f64::from(1.0f32 - data.reduction),
            1.0,
        )?;
        Ok(())
    }
}
fn cause<W: BlockLandingWorld>(
    world: &mut W,
    owner: DamageSourceOwner,
    kind: LandingDamage,
    distance: f64,
    multiplier: f32,
) -> Result<bool, LandingError<W::Error>> {
    let source = world
        .damage_source(owner, kind)
        .map_err(LandingError::World)?;
    world
        .cause_fall_damage(distance, multiplier, source)
        .map_err(LandingError::World)
}
