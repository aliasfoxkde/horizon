//! Player-specific hunger guards and virtual/direct state access distinctions.
use crate::food::FoodData;
/// What player food asks of the world.
pub trait PlayerFoodWorld {
    /// Its error.
    type Error;
    /// Reads the abilities field directly, not the virtual getAbilities method.
    fn invulnerable_direct(&self) -> bool;
    /// Whether the level is client-side.
    fn level_is_client(&mut self) -> Result<bool, Self::Error>;
    /// Adds exhaustion, read directly.
    fn add_exhaustion_direct(&mut self, value: f32) -> Result<(), Self::Error>;
    /// Whether it can eat, read directly.
    fn needs_food_direct(&mut self) -> Result<bool, Self::Error>;
    /// Whether it has enough food, through the virtual accessor.
    fn enough_food_virtual(&mut self) -> Result<bool, Self::Error>;
    /// Whether it may fly, through it.
    fn may_fly_virtual(&mut self) -> Result<bool, Self::Error>;
}
/// Adds exhaustion unless invulnerable or client-side.
pub fn cause_exhaustion<W: PlayerFoodWorld>(world: &mut W, value: f32) -> Result<(), W::Error> {
    if !world.invulnerable_direct() && !world.level_is_client()? {
        world.add_exhaustion_direct(value)?;
    }
    Ok(())
}
/// Whether the player can eat.
pub fn can_eat<W: PlayerFoodWorld>(world: &mut W, always_edible: bool) -> Result<bool, W::Error> {
    Ok(world.invulnerable_direct() || always_edible || world.needs_food_direct()?)
}
/// Whether it has enough food or may fly.
pub fn enough_food_for_manoeuvres<W: PlayerFoodWorld>(world: &mut W) -> Result<bool, W::Error> {
    Ok(world.enough_food_virtual()? || world.may_fly_virtual()?)
}
/// Binding for ordinary stored player state. Specialized entity implementations
/// can supply their own virtual food/ability lookups through PlayerFoodWorld.
pub struct StoredPlayerFood<'a> {
    /// The stored food data.
    pub food: &'a mut FoodData,
    /// Whether it is invulnerable.
    pub invulnerable: bool,
    /// Whether it runs client-side.
    pub client_side: bool,
    /// Whether it may fly.
    pub may_fly: bool,
}
impl PlayerFoodWorld for StoredPlayerFood<'_> {
    type Error = std::convert::Infallible;
    fn invulnerable_direct(&self) -> bool {
        self.invulnerable
    }
    fn level_is_client(&mut self) -> Result<bool, Self::Error> {
        Ok(self.client_side)
    }
    fn add_exhaustion_direct(&mut self, value: f32) -> Result<(), Self::Error> {
        self.food.add_exhaustion(value);
        Ok(())
    }
    fn needs_food_direct(&mut self) -> Result<bool, Self::Error> {
        Ok(self.food.needs_food())
    }
    fn enough_food_virtual(&mut self) -> Result<bool, Self::Error> {
        Ok(self.food.has_enough_food())
    }
    fn may_fly_virtual(&mut self) -> Result<bool, Self::Error> {
        Ok(self.may_fly)
    }
}
