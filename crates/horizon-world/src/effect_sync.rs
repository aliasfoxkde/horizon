//! Living effect particle, invisibility and glowing synchronization.
use std::sync::Arc;
use {
    crate::{active_effects::ActiveEffects, effect_particles::Particle},
    horizon_core::java_hash_map::JavaKey,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// An effect presence tracked as a shared flag.
pub enum Presence {
    /// Invisibility.
    Invisibility,
    /// Glowing.
    Glowing,
}

/// What effect syncing asks of the world.
pub trait EffectSyncWorld<H: JavaKey + Clone> {
    /// Its error.
    type Error;
    /// The entity data handle.
    type Data: Copy;
    /// The level handle.
    type Level: Copy;
    /// Direct entityData field access, retaining the selected object.
    fn data(&self) -> Self::Data;
    /// Stores the effect particles on the entity data.
    fn store_particles(
        &mut self,
        effects: &mut ActiveEffects<H>,
        data: Self::Data,
        particles: Arc<[Particle]>,
    ) -> Result<(), Self::Error>;
    /// Stores whether the effects are ambient on the entity data.
    fn store_ambient(
        &mut self,
        effects: &mut ActiveEffects<H>,
        data: Self::Data,
        ambient: bool,
    ) -> Result<(), Self::Error>;
    /// Actual registered factories are pure and cannot mutate the active map.
    fn particle(&self, effect: &H, ambient: bool) -> Result<Particle, Self::Error>;
    /// Whether the entity has an effect of the given presence kind.
    fn has_effect(
        &mut self,
        effects: &mut ActiveEffects<H>,
        kind: Presence,
    ) -> Result<bool, Self::Error>;
    /// The level handle for the entity.
    fn level(&mut self, effects: &mut ActiveEffects<H>) -> Result<Self::Level, Self::Error>;
    /// Whether the level runs on the client.
    fn is_client(
        &mut self,
        effects: &mut ActiveEffects<H>,
        level: Self::Level,
    ) -> Result<bool, Self::Error>;
    /// Whether the entity carries the glowing tag.
    fn glowing_tag(&self) -> bool;
    /// Writes the glowing tag.
    fn write_glowing_tag(&mut self, value: bool);
    /// Reads the shared data flags byte.
    fn read_flags(&self, data: Self::Data) -> Result<u8, Self::Error>;
    /// Writes the shared data flags byte.
    fn write_flags(
        &mut self,
        effects: &mut ActiveEffects<H>,
        data: Self::Data,
        flags: u8,
    ) -> Result<(), Self::Error>;
    /// Reads one shared flag bit.
    fn get_flag(&mut self, _: &mut ActiveEffects<H>, bit: i32) -> Result<bool, Self::Error>
    where
        Self: Sized,
    {
        shared_flag(self, bit)
    }
    /// Writes one shared flag bit.
    fn set_flag(
        &mut self,
        effects: &mut ActiveEffects<H>,
        bit: i32,
        value: bool,
    ) -> Result<(), Self::Error>
    where
        Self: Sized,
    {
        set_shared_flag(effects, self, bit, value)
    }
    /// Sets the invisibility flag (bit 5).
    fn set_invisible(
        &mut self,
        effects: &mut ActiveEffects<H>,
        value: bool,
    ) -> Result<(), Self::Error>
    where
        Self: Sized,
    {
        self.set_flag(effects, 5, value)
    }
    /// Whether the entity currently glows.
    fn currently_glowing(&mut self, effects: &mut ActiveEffects<H>) -> Result<bool, Self::Error>
    where
        Self: Sized,
    {
        currently_glowing(effects, self)
    }
    /// Removes the effect particles.
    fn remove_particles(&mut self, effects: &mut ActiveEffects<H>) -> Result<(), Self::Error>
    where
        Self: Sized,
    {
        remove_particles(effects, self)
    }
    /// Updates the invisibility state.
    fn update_invisibility(&mut self, effects: &mut ActiveEffects<H>) -> Result<(), Self::Error>
    where
        Self: Sized,
    {
        update_invisibility(effects, self)
    }
}
/// Whether every visible effect is ambient.
pub fn all_ambient<H: JavaKey + Clone>(effects: &ActiveEffects<H>) -> bool {
    effects.entries.entries().all(|(_, e)| {
        let e = e.read();
        !e.details.visible || e.details.ambient
    })
}
/// Sends each effect's particle to the world.
pub fn synchronize_particles<H: JavaKey + Clone, W: EffectSyncWorld<H>>(
    effects: &mut ActiveEffects<H>,
    world: &mut W,
) -> Result<(), W::Error> {
    // Registered factories have no world/map access. Their native stream pass
    // therefore preserves this order without a structural mutation callback.
    let particles = effects
        .entries
        .entries()
        .filter_map(|(_, e)| {
            let e = e.read();
            e.details
                .visible
                .then(|| world.particle(&e.effect, e.details.ambient))
        })
        .collect::<Result<Arc<[_]>, _>>()?;
    let data = world.data();
    world.store_particles(effects, data, particles)?;
    let data = world.data();
    let ambient = all_ambient(effects);
    world.store_ambient(effects, data, ambient)
}
/// Clears every effect's particle.
pub fn remove_particles<H: JavaKey + Clone, W: EffectSyncWorld<H>>(
    effects: &mut ActiveEffects<H>,
    world: &mut W,
) -> Result<(), W::Error> {
    let data = world.data();
    world.store_particles(effects, data, Arc::from([]))
}
/// Updates invisibility from the effects.
pub fn update_invisibility<H: JavaKey + Clone, W: EffectSyncWorld<H>>(
    effects: &mut ActiveEffects<H>,
    world: &mut W,
) -> Result<(), W::Error> {
    if effects.entries.is_empty() {
        world.remove_particles(effects)?;
        return world.set_invisible(effects, false);
    }
    let invisible = world.has_effect(effects, Presence::Invisibility)?;
    world.set_invisible(effects, invisible)?;
    synchronize_particles(effects, world)
}
/// One shared flag bit.
pub fn shared_flag<H: JavaKey + Clone, W: EffectSyncWorld<H>>(
    world: &W,
    bit: i32,
) -> Result<bool, W::Error> {
    let flags = i32::from(world.read_flags(world.data())? as i8);
    Ok(flags & 1i32.wrapping_shl(bit as u32) != 0)
}
/// Sets it.
pub fn set_shared_flag<H: JavaKey + Clone, W: EffectSyncWorld<H>>(
    effects: &mut ActiveEffects<H>,
    world: &mut W,
    bit: i32,
    value: bool,
) -> Result<(), W::Error> {
    let flags = i32::from(world.read_flags(world.data())? as i8);
    let mask = 1i32.wrapping_shl(bit as u32);
    let value = if value { flags | mask } else { flags & !mask } as u8;
    let data = world.data();
    world.write_flags(effects, data, value)
}
/// Whether it glows now.
pub fn currently_glowing<H: JavaKey + Clone, W: EffectSyncWorld<H>>(
    effects: &mut ActiveEffects<H>,
    world: &mut W,
) -> Result<bool, W::Error> {
    let level = world.level(effects)?;
    if !world.is_client(effects, level)? && world.has_effect(effects, Presence::Glowing)? {
        return Ok(true);
    }
    // Entity's base body repeats the virtual level/client lookups.
    let level = world.level(effects)?;
    if world.is_client(effects, level)? {
        world.get_flag(effects, 6)
    } else {
        Ok(world.glowing_tag())
    }
}
/// Writes the glowing tag and flag.
pub fn set_glowing_tag<H: JavaKey + Clone, W: EffectSyncWorld<H>>(
    effects: &mut ActiveEffects<H>,
    world: &mut W,
    value: bool,
) -> Result<(), W::Error> {
    world.write_glowing_tag(value);
    let glowing = world.currently_glowing(effects)?;
    world.set_flag(effects, 6, glowing)
}
/// Updates the glowing flag if it changed.
pub fn update_glowing<H: JavaKey + Clone, W: EffectSyncWorld<H>>(
    effects: &mut ActiveEffects<H>,
    world: &mut W,
) -> Result<(), W::Error> {
    let glowing = world.currently_glowing(effects)?;
    if world.get_flag(effects, 6)? != glowing {
        world.set_flag(effects, 6, glowing)?;
    }
    Ok(())
}
/// Sends the data if the effects changed.
pub fn update_dirty<H: JavaKey + Clone, W: EffectSyncWorld<H>>(
    effects: &mut ActiveEffects<H>,
    world: &mut W,
) -> Result<(), W::Error> {
    if effects.dirty {
        world.update_invisibility(effects)?;
        update_glowing(effects, world)?;
        effects.dirty = false;
    }
    Ok(())
}
