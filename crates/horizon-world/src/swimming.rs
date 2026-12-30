//! Entity swimming state transitions and the player's flying-ability guard.
use horizon_core::position::BlockPos;
/// What swimming asks of the world.
pub trait SwimmingWorld {
    /// Its error.
    type Error;
    /// Whether it swims.
    fn is_swimming(&mut self) -> Result<bool, Self::Error>;
    /// Whether it sprints.
    fn is_sprinting(&mut self) -> Result<bool, Self::Error>;
    /// Whether it is in water.
    fn is_in_water(&mut self) -> Result<bool, Self::Error>;
    /// Whether it is submerged.
    fn is_under_water(&mut self) -> Result<bool, Self::Error>;
    /// Whether it rides something.
    fn is_passenger(&mut self) -> Result<bool, Self::Error>;
    /// Whether its eyes were in water last tick.
    fn was_eye_in_water(&self) -> bool;
    /// Direct blockPosition field, captured after preceding virtual queries.
    fn block_position(&self) -> BlockPos;
    /// Whether a position holds water.
    fn water_at(&mut self, position: BlockPos) -> Result<bool, Self::Error>;
    /// Sets the swimming flag.
    fn set_swimming(&mut self, value: bool) -> Result<(), Self::Error>;
}
/// What it asks of a player.
pub trait PlayerSwimmingWorld: SwimmingWorld {
    /// Direct abilities.flying field; do not dispatch getAbilities here.
    fn flying_ability(&self) -> bool;
}
/// Whether it is underwater.
pub fn under_water<W: SwimmingWorld>(world: &mut W) -> Result<bool, W::Error> {
    Ok(world.was_eye_in_water() && world.is_in_water()?)
}
/// Whether it is in shallow water.
pub fn shallow_water<W: SwimmingWorld>(world: &mut W) -> Result<bool, W::Error> {
    Ok(world.is_in_water()? && !world.is_under_water()?)
}
/// Updates the swimming state.
pub fn update<W: SwimmingWorld>(world: &mut W) -> Result<(), W::Error> {
    let next = if world.is_swimming()? {
        world.is_sprinting()? && world.is_in_water()? && !world.is_passenger()?
    } else {
        world.is_sprinting()?
            && world.is_under_water()?
            && !world.is_passenger()?
            && world.water_at(world.block_position())?
    };
    world.set_swimming(next)
}
/// Updates it for a player, clearing flight.
pub fn update_player<W: PlayerSwimmingWorld>(world: &mut W) -> Result<(), W::Error> {
    if world.flying_ability() {
        world.set_swimming(false)
    } else {
        update(world)
    }
}
/// The fluid height at which a jump becomes possible.
pub fn fluid_jump_threshold(eye_height: f32) -> f64 {
    if f64::from(eye_height) < 0.4 {
        0.0
    } else {
        0.4
    }
}
