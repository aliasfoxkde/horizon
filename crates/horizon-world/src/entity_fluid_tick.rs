//! Entity water-entry effects and current forces around immersion updates.
use crate::entity_fluid::{
    CurrentTarget, EntityFluidInteraction, FluidInteractionError, FluidInteractionWorld, FluidTagId,
};
type WorldError<W> = <W as FluidInteractionWorld>::Error;
/// World hooks needed for entity fluid immersion updates.
pub trait EntityFluidTickWorld:
    FluidInteractionWorld + CurrentTarget<Error = WorldError<Self>>
{
    /// Whether the entity is currently pushed by a fluid.
    fn is_pushed_by_fluid(&mut self) -> Result<bool, WorldError<Self>>;
    /// Resets the entity's fall distance.
    fn reset_fall_distance(&mut self) -> Result<(), WorldError<Self>>;
    /// Whether the entity was touching water on the previous tick.
    fn was_touching_water(&self) -> bool;
    /// Whether this is the entity's first tick.
    fn first_tick(&self) -> bool;
    /// Plays the water-entry splash effect.
    fn water_splash(&mut self) -> Result<(), WorldError<Self>>;
    /// Records whether the entity is touching water for the next tick.
    fn set_was_touching_water(&mut self, value: bool);
    /// Whether lava is treated as fast-flowing here.
    fn fast_lava(&mut self) -> Result<bool, WorldError<Self>>;
}
/// The push predicate is queried twice: before resetting immersion state and
/// after water-entry effects. Water/lava membership is captured before effects.
pub fn update<W: EntityFluidTickWorld>(
    interaction: &mut EntityFluidInteraction,
    world: &mut W,
    water: FluidTagId,
    lava: FluidTagId,
    budget: usize,
) -> Result<bool, FluidInteractionError<WorldError<W>>> {
    let ignore = !world
        .is_pushed_by_fluid()
        .map_err(FluidInteractionError::World)?;
    let changed = interaction.update(world, ignore, budget)?;
    let in_water = interaction.is_in_fluid(world, water);
    let in_lava = interaction.is_in_fluid(world, lava);
    if in_water {
        world
            .reset_fall_distance()
            .map_err(FluidInteractionError::World)?;
        if !world.was_touching_water() && !world.first_tick() {
            world.water_splash().map_err(FluidInteractionError::World)?;
        }
    }
    world.set_was_touching_water(in_water);
    if world
        .is_pushed_by_fluid()
        .map_err(FluidInteractionError::World)?
    {
        if in_water {
            interaction
                .apply_current(world, water, 0.014)
                .map_err(FluidInteractionError::World)?;
        }
        if in_lava {
            let speed = if world.fast_lava().map_err(FluidInteractionError::World)? {
                0.007
            } else {
                0.0023333333333333335
            };
            interaction
                .apply_current(world, lava, speed)
                .map_err(FluidInteractionError::World)?;
        }
    }
    Ok(changed)
}
