//! Living item-blocking dispatch around direction and component reductions.
use crate::view_direction;
use horizon_core::geometry::Vec3;
/// What blocking an item needs from the world.
pub trait ItemBlockingWorld {
    /// Its error.
    type Error;
    /// An item handle.
    type Item: Copy;
    /// A blocking component.
    type Component: Copy;
    /// An entity handle.
    type Entity: Copy;
    /// A level handle.
    type Level: Copy;
    /// A hand.
    type Hand: Copy;
    /// The item blocking, if any.
    fn blocking_item(&mut self) -> Result<Option<Self::Item>, Self::Error>;
    /// Its blocking component.
    fn component(&mut self, item: Self::Item) -> Option<Self::Component>;
    /// Whether the hit bypasses it.
    fn bypasses_component(&mut self, component: Self::Component) -> Result<bool, Self::Error>;
    /// The entity directly behind the hit.
    fn direct_entity(&mut self) -> Result<Option<Self::Entity>, Self::Error>;
    /// Whether it is an arrow.
    fn is_arrow(&self, entity: Self::Entity) -> bool;
    /// Its pierce level.
    fn pierce_level(&mut self, arrow: Self::Entity) -> Result<i8, Self::Error>;
    /// Where the source is.
    fn source_position(&mut self) -> Result<Option<Vec3>, Self::Error>;
    /// The blocker's head yaw.
    fn head_yaw(&mut self) -> Result<f32, Self::Error>;
    /// Its position.
    fn position(&mut self) -> Result<Vec3, Self::Error>;
    /// How much of a hit the component blocks at an angle.
    fn resolve(
        &mut self,
        component: Self::Component,
        damage: f32,
        angle: f64,
    ) -> Result<f32, Self::Error>;
    /// The level.
    fn level(&mut self) -> Result<Self::Level, Self::Error>;
    /// The hand that used the item.
    fn used_hand(&mut self) -> Result<Self::Hand, Self::Error>;
    /// Damages the blocking item.
    fn hurt_blocking_item(
        &mut self,
        component: Self::Component,
        level: Self::Level,
        item: Self::Item,
        hand: Self::Hand,
        blocked: f32,
    ) -> Result<(), Self::Error>;
    /// Whether the source is a projectile.
    fn source_is_projectile(&mut self) -> Result<bool, Self::Error>;
    /// Whether an entity is living.
    fn is_living(&self, entity: Self::Entity) -> bool;
    /// Uses the original server-level argument, not the later virtual level.
    fn block_using_item(
        &mut self,
        attacker: Self::Entity,
        damage: f32,
        fully_blocked: bool,
    ) -> Result<(), Self::Error>;
}
/// The damage left after blocking, dispatching the item-blocked callback.
pub fn apply<W: ItemBlockingWorld>(world: &mut W, damage: f32) -> Result<f32, W::Error> {
    if damage <= 0.0 {
        return Ok(0.0);
    }
    let Some(item) = world.blocking_item()? else {
        return Ok(0.0);
    };
    let Some(component) = world.component(item) else {
        return Ok(0.0);
    };
    if world.bypasses_component(component)? {
        return Ok(0.0);
    }
    if let Some(entity) = world.direct_entity()?
        && world.is_arrow(entity)
        && world.pierce_level(entity)? > 0
    {
        return Ok(0.0);
    }
    let angle = if let Some(source) = world.source_position()? {
        let yaw = world.head_yaw()?;
        let position = world.position()?;
        view_direction::blocking_angle(source, position, yaw)
    } else {
        view_direction::BLOCKING_FALLBACK_ANGLE
    };
    let blocked = world.resolve(component, damage, angle)?;
    let level = world.level()?;
    let hand = world.used_hand()?;
    world.hurt_blocking_item(component, level, item, hand, blocked)?;
    if blocked > 0.0
        && !world.source_is_projectile()?
        && let Some(entity) = world.direct_entity()?
        && world.is_living(entity)
    {
        world.block_using_item(entity, damage, blocked >= damage)?;
    }
    Ok(blocked)
}
