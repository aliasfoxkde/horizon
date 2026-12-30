//! Powder snow collision over entity metadata and lazily queried walkability.
use crate::{collision_context::CollisionContext, entity_obstruction::EntityIdentity};
use horizon_core::{
    geometry::{Aabb, Vec3, VoxelShape},
    position::BlockPos,
};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug)]
/// An entity for powder snow collision.
pub struct PowderSnowEntity {
    /// How far it has fallen.
    pub fall_distance: f64,
    /// Whether it is a falling block.
    pub falling_block: bool,
}

/// What powder snow asks of the world.
pub trait PowderSnowWorld {
    /// Its error.
    type Error;
    /// Snapshot of the entity's fallDistance field and FallingBlockEntity type.
    fn powder_snow_entity(
        &mut self,
        entity: EntityIdentity,
    ) -> Result<PowderSnowEntity, Self::Error>;
    /// Whether the entity has the powder snow walkable tag.
    fn powder_snow_walkable_tag(&mut self, entity: EntityIdentity) -> Result<bool, Self::Error>;
    /// Invoke only for a living entity; item identity follows ItemStack.is,
    /// including its empty-stack normalization.
    fn feet_are_leather_boots(&mut self, entity: EntityIdentity) -> Result<bool, Self::Error>;
}

/// Whether an entity can walk on powder snow.
pub fn can_walk_on_powder_snow<W: PowderSnowWorld>(
    world: &mut W,
    entity: EntityIdentity,
    living: bool,
) -> Result<bool, W::Error> {
    if world.powder_snow_walkable_tag(entity)? {
        return Ok(true);
    }
    if living {
        return world.feet_are_leather_boots(entity);
    }
    Ok(false)
}

/// Its collision shape.
pub fn powder_snow_collision_shape<W: PowderSnowWorld>(
    world: &mut W,
    position: BlockPos,
    context: &CollisionContext<'_>,
) -> Result<VoxelShape, W::Error> {
    if context.is_placement() {
        return Ok(VoxelShape::empty());
    }
    let Some(entity) = context.entity() else {
        return Ok(VoxelShape::empty());
    };
    let snapshot = world.powder_snow_entity(entity)?;
    if snapshot.fall_distance > 2.5 {
        static FALLING: OnceLock<VoxelShape> = OnceLock::new();
        return Ok(FALLING
            .get_or_init(|| {
                VoxelShape::from_box(Aabb::new(
                    Vec3::ZERO,
                    Vec3::new(1.0, f64::from(0.9f32), 1.0),
                ))
                .expect("bounded falling powder snow shape")
            })
            .clone());
    }
    if snapshot.falling_block
        || (can_walk_on_powder_snow(world, entity, context.living_entity().is_some())?
            && context.is_above(&VoxelShape::block(), position, false)
            && !context.is_descending())
    {
        return Ok(VoxelShape::block());
    }
    Ok(VoxelShape::empty())
}
