//! Consume effects bound to an entity's shared active-effect storage.
use horizon_core::{position::BlockPos, random::RandomSource};
use {
    crate::{
        active_effects::{ActiveEffects, EffectHooks},
        consume_effect::EffectWorld,
        status_effect::EffectInstance,
    },
    horizon_core::java_hash_map::JavaKey,
};

/// Actor and level services used alongside concrete status storage. Callbacks
/// receive the live storage so reentrant mutations remain visible to the next
/// operation. Random handles identify streams independently of actor changes.
pub trait ConsumeHooks<H: JavaKey + Clone, S, Set>: EffectHooks<H> {
    /// A random handle.
    type Random: Copy;
    /// A random source.
    type Rng: RandomSource;
    /// A sound category.
    type SoundCategory;
    /// The random handle.
    fn get_random(&mut self, storage: &mut ActiveEffects<H>) -> Result<Self::Random, Self::Error>;
    /// The random source for the handle.
    fn random_source(&mut self, random: Self::Random) -> &mut Self::Rng;
    /// The effect set as effect handles.
    fn effect_set(&self, set: &Set) -> Vec<H>;
    /// The block position.
    fn block_position(&mut self, storage: &mut ActiveEffects<H>) -> Result<BlockPos, Self::Error>;
    /// The sound category.
    fn sound_category(
        &mut self,
        storage: &mut ActiveEffects<H>,
    ) -> Result<Self::SoundCategory, Self::Error>;
    /// The native call excludes no entity and uses unit volume and pitch.
    fn play_sound(
        &mut self,
        storage: &mut ActiveEffects<H>,
        level: Self::Level,
        position: BlockPos,
        sound: S,
        category: Self::SoundCategory,
    ) -> Result<(), Self::Error>;
}

/// Consuming an item over active effects and a world.
pub struct StoredConsume<'a, H, W> {
    /// The effects to consume over.
    pub effects: &'a mut ActiveEffects<H>,
    /// The world.
    pub world: &'a mut W,
}
impl<H: JavaKey + Clone, S, Set, W: ConsumeHooks<H, S, Set>> EffectWorld<H, S, Set>
    for StoredConsume<'_, H, W>
{
    type Error = W::Error;
    type Level = W::Level;
    type Random = W::Random;
    type Source = W::Rng;
    type SoundCategory = W::SoundCategory;

    fn get_random(&mut self) -> Result<Self::Random, Self::Error> {
        self.world.get_random(self.effects)
    }
    fn random_source(&mut self, random: Self::Random) -> &mut Self::Source {
        self.world.random_source(random)
    }
    fn add_effect(&mut self, effect: EffectInstance<H>) -> Result<bool, Self::Error> {
        self.effects.add(effect, None, self.world)
    }
    fn effect_set(&self, set: &Set) -> Vec<H> {
        self.world.effect_set(set)
    }
    fn remove_effect(&mut self, effect: H) -> Result<bool, Self::Error> {
        self.effects.remove(&effect, self.world)
    }
    fn remove_all_effects(&mut self) -> Result<bool, Self::Error> {
        self.effects.remove_all(self.world)
    }
    fn block_position(&mut self) -> Result<BlockPos, Self::Error> {
        self.world.block_position(self.effects)
    }
    fn sound_category(&mut self) -> Result<Self::SoundCategory, Self::Error> {
        self.world.sound_category(self.effects)
    }
    fn play_sound(
        &mut self,
        level: Self::Level,
        position: BlockPos,
        sound: S,
        category: Self::SoundCategory,
    ) -> Result<(), Self::Error> {
        self.world
            .play_sound(self.effects, level, position, sound, category)
    }
}
