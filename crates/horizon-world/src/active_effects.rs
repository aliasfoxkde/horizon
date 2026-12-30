//! Living entity status storage and add/replace/remove lifecycle ordering.
use {
    crate::status_effect::EffectInstance,
    horizon_core::java_hash_map::{JavaHashMap, JavaKey},
};

/// A living entity's active status effects.
pub struct ActiveEffects<H> {
    /// LivingEntity schedules effect synchronization from construction.
    pub dirty: bool,
    /// Native activeEffects is exposed by getActiveEffectsMap. Direct mutations
    /// bypass lifecycle notifications, but retain the map's iterator semantics.
    pub entries: JavaHashMap<H, EffectInstance<H>>,
}
impl<H: JavaKey> Default for ActiveEffects<H> {
    fn default() -> Self {
        Self {
            entries: JavaHashMap::default(),
            dirty: true,
        }
    }
}
/// What effect changes ask of the world.
pub trait EffectHooks<H: JavaKey + Clone> {
    /// Its error.
    type Error;
    /// Where an effect came from.
    type Source: Clone;
    /// A level handle.
    type Level: Copy;
    /// Whether an effect may be added.
    fn can_be_affected(
        &mut self,
        storage: &mut ActiveEffects<H>,
        incoming: EffectInstance<H>,
    ) -> Result<bool, Self::Error>;
    /// After one is added.
    fn on_added(
        &mut self,
        storage: &mut ActiveEffects<H>,
        incoming: EffectInstance<H>,
        source: Option<Self::Source>,
    ) -> Result<(), Self::Error>;
    /// After one is replaced.
    fn on_updated(
        &mut self,
        storage: &mut ActiveEffects<H>,
        existing: EffectInstance<H>,
        reapply: bool,
        source: Option<Self::Source>,
    ) -> Result<(), Self::Error>;
    /// Concrete MobEffect.onEffectAdded dispatch, after the actor callback.
    fn effect_added(
        &mut self,
        storage: &mut ActiveEffects<H>,
        effect: H,
        amplifier: i32,
    ) -> Result<(), Self::Error>;
    /// After one starts.
    fn effect_started(
        &mut self,
        storage: &mut ActiveEffects<H>,
        effect: H,
        amplifier: i32,
    ) -> Result<(), Self::Error>;
    /// The level.
    fn level(&mut self, storage: &mut ActiveEffects<H>) -> Result<Self::Level, Self::Error>;
    /// Whether this side is the client.
    fn is_client(
        &mut self,
        storage: &mut ActiveEffects<H>,
        level: Self::Level,
    ) -> Result<bool, Self::Error>;
    /// After some are removed.
    fn on_removed(
        &mut self,
        storage: &mut ActiveEffects<H>,
        effects: Vec<EffectInstance<H>>,
    ) -> Result<(), Self::Error>;
    /// An effect instance, by default from storage.
    fn get_effect(
        &mut self,
        storage: &mut ActiveEffects<H>,
        effect: H,
    ) -> Result<Option<EffectInstance<H>>, Self::Error> {
        Ok(storage.get(&effect))
    }
    /// Entity.isRemoved is a final field-based query.
    /// Whether the actor is gone.
    fn actor_removed(&self) -> bool;
}
impl<H: JavaKey + Clone> ActiveEffects<H> {
    /// One effect, if active.
    pub fn get(&self, effect: &H) -> Option<EffectInstance<H>> {
        self.entries.get(effect).cloned()
    }
    /// Whether one is active.
    pub fn has(&self, effect: &H) -> bool {
        self.entries.get(effect).is_some()
    }
    /// Adds or updates one through the hooks, returning whether it changed.
    pub fn add<W: EffectHooks<H>>(
        &mut self,
        incoming: EffectInstance<H>,
        source: Option<W::Source>,
        world: &mut W,
    ) -> Result<bool, W::Error> {
        if !world.can_be_affected(self, incoming.clone())? {
            return Ok(false);
        }
        let key = incoming.read().effect.clone();
        let existing = self.get(&key);
        let mut changed = false;
        if let Some(existing) = existing {
            if existing.update(&incoming) {
                world.on_updated(self, existing, true, source)?;
                changed = true;
            }
        } else {
            self.entries.put(key, incoming.clone());
            world.on_added(self, incoming.clone(), source)?;
            changed = true;
            let data = incoming.read();
            let effect = data.effect.clone();
            let amplifier = data.details.amplifier;
            drop(data);
            world.effect_added(self, effect, amplifier)?;
        }
        let data = incoming.read();
        let effect = data.effect.clone();
        let amplifier = data.details.amplifier;
        drop(data);
        world.effect_started(self, effect, amplifier)?;
        Ok(changed)
    }
    /// Adds one, blending from any previous instance.
    pub fn force_add<W: EffectHooks<H>>(
        &mut self,
        incoming: EffectInstance<H>,
        source: Option<W::Source>,
        world: &mut W,
    ) -> Result<(), W::Error> {
        if !world.can_be_affected(self, incoming.clone())? {
            return Ok(());
        }
        let key = incoming.read().effect.clone();
        let previous = self.entries.put(key, incoming.clone());
        if let Some(previous) = previous {
            incoming.copy_blend_from(&previous);
            world.on_updated(self, incoming, true, source)?;
        } else {
            world.on_added(self, incoming, source)?;
        }
        Ok(())
    }
    /// Removes one without telling the world.
    pub fn remove_no_update(&mut self, effect: &H) -> Option<EffectInstance<H>> {
        self.entries.remove(effect)
    }
    /// Removes one, telling the world.
    pub fn remove<W: EffectHooks<H>>(
        &mut self,
        effect: &H,
        world: &mut W,
    ) -> Result<bool, W::Error> {
        if let Some(instance) = self.remove_no_update(effect) {
            world.on_removed(self, vec![instance])?;
            Ok(true)
        } else {
            Ok(false)
        }
    }
    /// Removes every one on the server.
    pub fn remove_all<W: EffectHooks<H>>(&mut self, world: &mut W) -> Result<bool, W::Error> {
        let level = world.level(self)?;
        if world.is_client(self, level)? || self.entries.is_empty() {
            return Ok(false);
        }
        let previous = self.entries.copied();
        self.entries.clear();
        let values = previous.entries().map(|(_, v)| v.clone()).collect();
        world.on_removed(self, values)?;
        Ok(true)
    }
    /// A displayed effect's blend factor.
    pub fn blend_factor<W: EffectHooks<H>>(
        &mut self,
        effect: H,
        partial: f32,
        world: &mut W,
    ) -> Result<f32, W::Error> {
        let effect = world.get_effect(self, effect)?;
        Ok(effect.map_or(0.0, |e| e.blend_factor(partial, world.actor_removed())))
    }
}
