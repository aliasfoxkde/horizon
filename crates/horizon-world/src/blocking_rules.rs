//! Blocks-attacks scalar reduction, delay/cooldown and item-damage rules.
//! Direction calculation, component codecs, equipment mutation and sounds are
//! separate services; angles here are the native caller's radians.
/// Whether a source is of a damage-type set.
pub trait TypeMatchWorld {
    /// Its error.
    type Error;
    /// A set handle.
    type Set: Copy;
    /// Whether the source is in a set.
    fn source_in_set(&mut self, set: Self::Set) -> Result<bool, Self::Error>;
}
#[derive(Clone, Copy, Debug)]
/// One blocking reduction: angle, optional type set, flat and scaled amounts.
pub struct DamageReduction<S> {
    /// The widest angle it covers, in degrees.
    pub horizontal_angle: f32,
    /// The damage types it applies to, if limited.
    pub types: Option<S>,
    /// The flat amount blocked.
    pub base: f32,
    /// The share of the damage blocked.
    pub factor: f32,
}
fn min(a: f32, b: f32) -> f32 {
    if a.is_nan() || b.is_nan() {
        f32::NAN
    } else if a == 0.0 && b == 0.0 {
        f32::from_bits(a.to_bits() | b.to_bits())
    } else {
        a.min(b)
    }
}
fn clamp(value: f32, damage: f32) -> f32 {
    if value < 0.0 { 0.0 } else { min(value, damage) }
}
fn round(value: f32) -> i32 {
    (f64::from(value) + 0.5).floor() as i32
}
impl<S: Copy> DamageReduction<S> {
    /// The damage it blocks, zero outside its angle or types.
    pub fn resolve<W: TypeMatchWorld<Set = S>>(
        &self,
        world: &mut W,
        damage: f32,
        angle: f64,
    ) -> Result<f32, W::Error> {
        if angle > f64::from(0.017_453_292_f32 * self.horizontal_angle) {
            return Ok(0.0);
        }
        if let Some(set) = self.types
            && !world.source_in_set(set)?
        {
            return Ok(0.0);
        }
        Ok(clamp(self.base + self.factor * damage, damage))
    }
}
#[derive(Clone, Copy, Debug)]
/// Durability cost of blocking a hit with an item.
pub struct ItemDamageFunction {
    /// The damage above which the item takes damage.
    pub threshold: f32,
    /// The flat durability cost.
    pub base: f32,
    /// The share of the damage added.
    pub factor: f32,
}
impl ItemDamageFunction {
    /// The durability the item loses.
    pub fn apply(self, damage: f32) -> i32 {
        if damage < self.threshold {
            0
        } else {
            (self.base + self.factor * damage).floor() as i32
        }
    }
}
#[derive(Clone, Debug)]
/// Shield-style blocking delay, disable scaling and ordered reductions.
pub struct BlockingRules<S> {
    /// The delay before blocking starts.
    pub delay_seconds: f32,
    /// How long a disable lasts per second.
    pub disable_scale: f32,
    /// The reductions applied in order.
    pub reductions: Vec<DamageReduction<S>>,
    /// How the item is damaged.
    pub item_damage: ItemDamageFunction,
}
impl<S: Copy> BlockingRules<S> {
    /// The delay in ticks.
    pub fn delay_ticks(&self) -> i32 {
        round(self.delay_seconds * 20.0)
    }
    /// The disable time in ticks.
    pub fn disable_ticks(&self, seconds: f32) -> i32 {
        let duration = seconds * self.disable_scale;
        if duration > 0.0 {
            round(duration * 20.0)
        } else {
            0
        }
    }
    /// The total damage blocked.
    pub fn resolve<W: TypeMatchWorld<Set = S>>(
        &self,
        world: &mut W,
        damage: f32,
        angle: f64,
    ) -> Result<f32, W::Error> {
        let mut blocked = 0.0;
        for reduction in &self.reductions {
            blocked += reduction.resolve(world, damage, angle)?;
        }
        Ok(clamp(blocked, damage))
    }
}
