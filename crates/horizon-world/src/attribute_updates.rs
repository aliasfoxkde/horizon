//! Consequences of LivingEntity attribute changes, preserving virtual call order.
use crate::living_health::{self, HealthWorld};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// An attribute whose change has consequences.
pub enum UpdatedAttribute {
    /// Maximum health.
    MaxHealth,
    /// Maximum absorption.
    MaxAbsorption,
    /// Scale, which changes its dimensions.
    Scale,
    /// Waypoint tracking range.
    WaypointRange,
    /// Anything else.
    Other,
}
/// What attribute updates ask of the world.
pub trait UpdateWorld<H>: HealthWorld {
    /// A level handle.
    type Level: Copy;
    /// A waypoint manager handle.
    type Manager: Copy;
    /// An attributes handle.
    type Attributes: Copy;
    /// Which consequence an attribute has.
    fn attribute_kind(&self, attribute: &H) -> UpdatedAttribute;
    /// Its absorption.
    fn absorption(&mut self) -> Result<f32, Self::Error>;
    /// Refreshes its dimensions after a scale change.
    fn refresh_dimensions(&mut self) -> Result<(), Self::Error>;
    /// The level.
    fn level(&mut self) -> Result<Self::Level, Self::Error>;
    /// Whether a level is the server's.
    fn is_server_level(&self, level: Self::Level) -> bool;
    /// The waypoint manager of a level.
    fn waypoint_manager(&mut self, level: Self::Level) -> Result<Self::Manager, Self::Error>;
    /// Direct attributes field, read after obtaining the waypoint manager.
    fn attributes_field(&self) -> Self::Attributes;
    /// A value through the attributes handle.
    fn attribute_value_in(
        &mut self,
        attributes: Self::Attributes,
        attribute: H,
    ) -> Result<f64, Self::Error>;
    /// Starts or stops tracking a waypoint.
    fn track_waypoint(&mut self, manager: Self::Manager, track: bool) -> Result<(), Self::Error>;
}
/// Runs the consequences of one attribute change.
pub fn updated<H, W: UpdateWorld<H>>(world: &mut W, attribute: H) -> Result<(), W::Error> {
    match world.attribute_kind(&attribute) {
        UpdatedAttribute::MaxHealth => {
            let maximum = world.max_health_attribute()? as f32;
            if world.health()? > maximum {
                world.dispatch_set_health(maximum)?;
            }
        }
        UpdatedAttribute::MaxAbsorption => {
            let maximum = world.max_absorption_attribute()? as f32;
            if world.absorption()? > maximum {
                living_health::set_absorption(world, maximum)?;
            }
        }
        UpdatedAttribute::Scale => world.refresh_dimensions()?,
        UpdatedAttribute::WaypointRange => {
            let level = world.level()?;
            if world.is_server_level(level) {
                let manager = world.waypoint_manager(level)?;
                let attributes = world.attributes_field();
                let range = world.attribute_value_in(attributes, attribute)?;
                world.track_waypoint(manager, range > 0.0)?;
            }
        }
        UpdatedAttribute::Other => {}
    }
    Ok(())
}
