//! Collision queries over a captured entity state. Entity lifecycle, mutable
//! inventory ownership and experimental minecart contexts are supplied separately.
use crate::{entity_obstruction::EntityIdentity, fluid::FluidState};
use horizon_core::{
    geometry::{Axis, VoxelShape},
    position::BlockPos,
};

/// A main-hand stack snapshot. Item names must be canonical registry identifiers.
#[derive(Clone, Copy, Debug)]
pub struct CollisionItem<'a> {
    /// The item's id.
    pub item: &'a str,
    /// How many.
    pub count: i32,
}
impl CollisionItem<'_> {
    /// The canonical empty stack.
    pub const EMPTY: Self = Self {
        item: "minecraft:air",
        count: 0,
    };

    /// Whether it holds an item, treating empty stacks as air.
    pub fn is_item(self, item: &str) -> bool {
        // ItemStack.typeHolder substitutes AIR for every empty stack, including
        // stacks whose stored item is non-air but whose count is nonpositive.
        let held = if self.count <= 0 {
            "minecraft:air"
        } else {
            self.item
        };
        held == item
    }
}

/// Classification supplied by the caller that owns the actual entity, never inferred
/// from its runtime ID. Living means a non-player living entity. None preserves
/// defaults for entity-less queries and callers which have not captured a class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// What an entity is, as its owner classified it.
pub enum EntityContextKind {
    /// An item entity.
    Item,
    /// A player.
    Player,
    /// A non-player living entity.
    Living,
    /// Anything else.
    Other,
    /// No entity.
    None,
}
impl EntityContextKind {
    pub(crate) fn index(self) -> Option<usize> {
        match self {
            Self::Item => Some(0),
            Self::Player => Some(1),
            Self::Living => Some(2),
            Self::Other => Some(3),
            Self::None => None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
/// The entity a collision query runs for.
pub struct CollisionEntity<'a> {
    /// Its identity.
    pub identity: EntityIdentity,
    /// Its classification.
    pub kind: EntityContextKind,
    /// Entity.getY(), not the minimum Y of its bounding box.
    pub y: f64,
    /// Whether it moved downward this tick.
    pub descending: bool,
    /// None for nonliving entities; Some(EMPTY) for an empty-handed living one.
    pub main_hand: Option<CollisionItem<'a>>,
}

#[derive(Clone, Copy, Debug)]
enum Height {
    Default,
    Bottom(f64),
}

#[derive(Clone, Copy, Debug)]
/// Everything a collision query needs from the world.
pub struct CollisionContext<'a> {
    height: Height,
    descending: bool,
    placement: bool,
    always_fluid: bool,
    held: CollisionItem<'a>,
    entity: Option<EntityIdentity>,
    living: bool,
    kind: EntityContextKind,
    position_only: bool,
}
impl<'a> CollisionContext<'a> {
    /// A context with nothing in it.
    pub const fn empty(always_fluid: bool) -> Self {
        Self {
            height: Height::Default,
            descending: false,
            placement: false,
            always_fluid,
            held: CollisionItem::EMPTY,
            entity: None,
            living: false,
            kind: EntityContextKind::None,
            position_only: false,
        }
    }

    /// A context for a query at a height.
    pub const fn position(y: f64) -> Self {
        Self {
            height: Height::Bottom(y),
            position_only: true,
            ..Self::empty(false)
        }
    }

    /// The same context for an entity that is (or is not) sneaking. Only block
    /// shapes that read `isDescending` (scaffolding) see the difference.
    pub const fn with_descending(mut self, descending: bool) -> Self {
        self.descending = descending;
        self
    }

    /// The entity class a position context stands for, so declared context shapes for that class
    /// (`collision_context_shapes`, a mod's vanilla block shapes) apply. Nothing else changes: the
    /// context still has no entity for the rules that read one (powder snow, liquids).
    pub const fn with_entity_kind(mut self, kind: EntityContextKind) -> Self {
        self.kind = kind;
        self
    }

    /// Ordinary EntityCollisionContext. The native factory overload taking an
    /// explicit fluid flag also uses this path for experimental minecarts.
    pub fn for_entity(entity: CollisionEntity<'a>, always_fluid: bool) -> Self {
        Self {
            height: Height::Bottom(entity.y),
            descending: entity.descending,
            placement: false,
            always_fluid,
            held: entity.main_hand.unwrap_or(CollisionItem::EMPTY),
            entity: Some(entity.identity),
            living: entity.main_hand.is_some(),
            kind: entity.kind,
            position_only: false,
        }
    }

    /// `player`, when present, must describe a player (and thus a living entity).
    pub fn placement(player: Option<CollisionEntity<'a>>) -> Self {
        let y = player.map_or(-f64::MAX, |player| player.y);
        Self::with_position(player, y)
    }

    /// Native withPosition is a placement context. A missing entity ignores y.
    pub fn with_position(entity: Option<CollisionEntity<'a>>, y: f64) -> Self {
        let mut context = entity.map_or_else(
            || Self {
                height: Height::Bottom(-f64::MAX),
                ..Self::empty(false)
            },
            |entity| Self {
                height: Height::Bottom(y),
                ..Self::for_entity(entity, false)
            },
        );
        context.placement = true;
        context
    }

    /// The querying entity's kind.
    pub fn entity_kind(&self) -> EntityContextKind {
        self.kind
    }

    /// Its identity, if any.
    pub fn entity(&self) -> Option<EntityIdentity> {
        self.entity
    }
    /// It, if it is living.
    pub fn living_entity(&self) -> Option<EntityIdentity> {
        self.entity.filter(|_| self.living)
    }
    /// Whether it moves down.
    pub fn is_descending(&self) -> bool {
        self.descending
    }
    /// Whether it is a placement context.
    pub fn is_placement(&self) -> bool {
        self.placement
    }
    /// Whether fluids always collide.
    pub fn always_collide_with_fluid(&self) -> bool {
        self.always_fluid
    }
    /// Whether it holds an item.
    pub fn is_holding_item(&self, item: &str) -> bool {
        !self.position_only && self.held.is_item(item)
    }

    /// Whether a shape is above a position.
    pub fn is_above(&self, shape: &VoxelShape, position: BlockPos, default: bool) -> bool {
        match self.height {
            Height::Default => default,
            Height::Bottom(bottom) => {
                bottom > (f64::from(position.y) + shape.max(Axis::Y) - f64::from(1.0e-5f32))
            }
        }
    }

    /// The living-entity callback receives the second fluid even when both fluid
    /// types belong to the same family. Preserve its side effects and failures.
    pub fn can_stand_on_fluid<E>(
        &self,
        first: FluidState,
        second: FluidState,
        mut entity_can_stand: impl FnMut(EntityIdentity, FluidState) -> Result<bool, E>,
    ) -> Result<bool, E> {
        if !self.living {
            return Ok(false);
        }
        Ok(
            entity_can_stand(self.entity.expect("living context has an entity"), second)?
                && !first.kind().same_family(second.kind()),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_position_context_with_a_class_picks_its_shapes_and_keeps_no_entity() {
        let context = CollisionContext::position(64.0)
            .with_descending(true)
            .with_entity_kind(EntityContextKind::Player);
        assert_eq!(context.entity_kind(), EntityContextKind::Player);
        assert!(context.is_descending());
        assert!(context.entity().is_none());
        assert!(context.living_entity().is_none());
        assert_eq!(
            CollisionContext::position(64.0).entity_kind(),
            EntityContextKind::None
        );
    }
}
