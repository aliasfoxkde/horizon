//! Food component listener: consumption sounds, stored hunger and burp ordering.
use crate::food::FoodData;
use horizon_core::{geometry::Vec3, random::RandomSource};
#[derive(Clone, Copy, Debug)]
/// A food's nutrition and saturation.
pub struct FoodProperties {
    /// How many half-shanks it restores.
    pub nutrition: i32,
    /// The saturation it adds.
    pub saturation: f32,
    /// Whether it may be eaten when full.
    pub can_always_eat: bool,
}
impl PartialEq for FoodProperties {
    fn eq(&self, other: &Self) -> bool {
        let bits = |f: f32| if f.is_nan() { 0x7fc00000 } else { f.to_bits() };
        self.nutrition == other.nutrition
            && bits(self.saturation) == bits(other.saturation)
            && self.can_always_eat == other.can_always_eat
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Which volume slider a sound follows.
pub enum SoundCategory {
    /// The general slider.
    Neutral,
    /// The players slider.
    Players,
}
/// A sound to play when something is consumed.
pub struct ConsumptionSound<L, S> {
    /// The level.
    pub level: L,
    /// Where it sounds.
    pub position: Vec3,
    /// Which sound.
    pub sound: S,
    /// Its category.
    pub category: SoundCategory,
    /// Its volume.
    pub volume: f32,
    /// Its pitch.
    pub pitch: f32,
}
/// What consuming food asks of the world.
pub trait FoodConsumptionWorld {
    /// Its error.
    type Error;
    /// A level handle.
    type Level: Copy;
    /// A sound id.
    type Sound: Clone;
    /// A random handle.
    type Random: Copy;
    /// The random source.
    type Source: RandomSource;
    /// The level random.
    fn get_random(&mut self) -> Result<Self::Random, Self::Error>;
    /// It as a source.
    fn random_source(&mut self, random: Self::Random) -> &mut Self::Source;
    /// Entity coordinate getters read its position field directly.
    fn position(&self) -> Vec3;
    /// Whether the eater is a player.
    fn is_player(&self) -> bool;
    /// The virtual player getter may change which stored FoodData is returned.
    fn food_data(&mut self) -> Result<&mut FoodData, Self::Error>;
    /// Native level sound call excludes no source entity (source argument null).
    fn play_sound(
        &mut self,
        sound: ConsumptionSound<Self::Level, Self::Sound>,
    ) -> Result<(), Self::Error>;
}
impl FoodProperties {
    /// Plays the consumption sounds and applies nutrition and saturation.
    pub fn on_consume<W: FoodConsumptionWorld>(
        &self,
        world: &mut W,
        level: W::Level,
        consume_sound: W::Sound,
        burp_sound: W::Sound,
    ) -> Result<(), W::Error> {
        let random = world.get_random()?;
        let position = world.position();
        let pitch = world.random_source(random).triangle_float(1.0, 0.4);
        world.play_sound(ConsumptionSound {
            level,
            position,
            sound: consume_sound,
            category: SoundCategory::Neutral,
            volume: 1.0,
            pitch,
        })?;
        if world.is_player() {
            world
                .food_data()?
                .eat_properties(self.nutrition, self.saturation);
            let position = world.position();
            let pitch = 0.9f32 + world.random_source(random).next_float() * (1.0f32 - 0.9f32);
            world.play_sound(ConsumptionSound {
                level,
                position,
                sound: burp_sound,
                category: SoundCategory::Players,
                volume: 0.5,
                pitch,
            })?;
        }
        Ok(())
    }
}
