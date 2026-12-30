//! Native post-collision restitution, including lazy bounce queries and effects.
use crate::registry::BlockStateId;
use horizon_core::{geometry::Vec3, position::BlockPos};

/// What a resting movement saw.
pub struct RestitutionInput {
    /// The block hit.
    pub block: BlockStateId,
    /// Whether it hit along x.
    pub collided_x: bool,
    /// Along z.
    pub collided_z: bool,
    /// Whether it hit vertically.
    pub vertical_collision: bool,
    /// Whether something was below.
    pub collision_below: bool,
    /// Whether it is living.
    pub living: bool,
    /// The movement after collision.
    pub resolved_movement: Vec3,
    /// Its fall distance.
    pub fall_distance: f64,
}
/// What restitution asks of the world.
pub trait RestitutionWorld {
    /// Its error.
    type Error;
    /// Whether bouncing is suppressed.
    fn suppressing_bounce(&mut self) -> Result<bool, Self::Error>;
    /// Its bounciness.
    fn entity_bounciness(&mut self) -> Result<f64, Self::Error>;
    /// Its velocity.
    fn velocity(&mut self) -> Result<Vec3, Self::Error>;
    /// Its gravity.
    fn effective_gravity(&mut self) -> Result<f64, Self::Error>;
    /// Whether a block suppresses bouncing.
    fn block_suppresses_bounce(&mut self, block: BlockStateId) -> Result<bool, Self::Error>;
    /// Its restitution.
    fn block_bounce_restitution(&mut self, block: BlockStateId) -> Result<f32, Self::Error>;
    /// The air drag.
    fn air_drag(&mut self) -> Result<f32, Self::Error>;
    /// The block under it.
    fn movement_support_position(&mut self) -> Result<BlockPos, Self::Error>;
    /// `Block.bounceOn`: the entity bounced off `block`; `movement` is what the bounce leaves
    /// it, and the answer is what it keeps (a block part may change it).
    fn bounce_on(
        &mut self,
        block: BlockStateId,
        position: BlockPos,
        fall_distance: f64,
        movement: Vec3,
    ) -> Result<Vec3, Self::Error>;
    /// Sends the bounce event.
    fn bounce_event(&mut self) -> Result<(), Self::Error>;
    /// Native field write after bounce callbacks and before setting velocity.
    fn mark_position_for_sync(&mut self);
    /// Sets its velocity.
    fn set_velocity(&mut self, velocity: Vec3) -> Result<(), Self::Error>;
}
fn java_max(a: f64, b: f64) -> f64 {
    if a.is_nan() {
        a
    } else if b.is_nan() {
        b
    } else if a == 0.0 && b == 0.0 {
        f64::from_bits(a.to_bits() & b.to_bits())
    } else {
        a.max(b)
    }
}
/// Provider errors preserve already performed effects; no rollback is attempted.
/// Call only when Entity.move's simulation/collision guards request restitution.
pub fn restitute_movement<W: RestitutionWorld>(
    world: &mut W,
    input: RestitutionInput,
) -> Result<(), W::Error> {
    let mut bounce = if world.suppressing_bounce()? {
        0.0
    } else {
        world.entity_bounciness()?
    };
    let old = world.velocity()?;
    let mut velocity = old;
    if input.collided_x {
        velocity.x = -old.x * bounce;
    }
    if input.collided_z {
        velocity.z = -old.z * bounce;
    }
    let mut emit = bounce > 0.0 && (input.collided_x || input.collided_z);
    if input.vertical_collision {
        if input.collision_below {
            if -old.y <= world.effective_gravity()?
                || world.suppressing_bounce()?
                || world.block_suppresses_bounce(input.block)?
            {
                bounce = 0.0;
            } else {
                let mut block = world.block_bounce_restitution(input.block)?;
                if !input.living {
                    block *= 0.8f32;
                }
                bounce = java_max(bounce, f64::from(block));
            }
        }
        let (gravity, drag) = if bounce > 0.0 {
            let fraction = input.resolved_movement.y / old.y;
            let gravity = fraction * world.effective_gravity()?;
            let drag = 1.0 + fraction * (f64::from(world.air_drag()?) - 1.0);
            emit = true;
            (gravity, drag)
        } else {
            (0.0, 1.0)
        };
        velocity.y = (gravity - old.y) * drag * bounce;
    }
    if emit {
        let position = world.movement_support_position()?;
        velocity = world.bounce_on(input.block, position, input.fall_distance, velocity)?;
        world.bounce_event()?;
        world.mark_position_for_sync();
    }
    world.set_velocity(velocity)
}
