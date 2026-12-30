//! Moving-structure carriers. Slices of the moving structures design
//! (`docs/design/mod-api/moving-structures.md`) landed so far as
//! pure, disabled pieces with no gameplay wiring: the rigid contact
//! kernel (slice 5) as a geometry harness, and the carrier data model
//! with its bounded NBT codec (slice 1, board issue 1).

/// Bounded NBT codec for the carrier data model.
pub mod codec;
/// Rigid contact geometry kernel for moving-structure carriers.
pub mod contact;
/// Carrier data model: identity, transform and local cells.
pub mod model;
/// Strict region reads used when recovering carriers.
pub mod region_strict;
