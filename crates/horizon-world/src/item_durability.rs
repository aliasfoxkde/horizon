//! Item-stack durability storage and mutation ordering. This is the durability
//! projection of a stack, not a replacement for its complete component map.
#[derive(Clone, Debug, PartialEq, Eq)]
/// A stack's durability projection.
pub struct DurabilityStack {
    /// How many are in the stack.
    pub count: i32,
    /// Whether the stack is air.
    pub air: bool,
    /// The most damage it takes.
    pub max_damage: Option<i32>,
    /// How damaged it is.
    pub damage: Option<i32>,
    /// Whether it never breaks.
    pub unbreakable: bool,
}

impl DurabilityStack {
    /// Whether it holds nothing.
    pub fn is_empty(&self) -> bool {
        self.air || self.count <= 0
    }
    /// How many, or zero when empty.
    pub fn count(&self) -> i32 {
        if self.is_empty() { 0 } else { self.count }
    }
    /// The most damage, or zero when empty.
    pub fn max_damage(&self) -> i32 {
        if self.is_empty() {
            0
        } else {
            self.max_damage.unwrap_or(0)
        }
    }
    /// How damaged, clamped to the most.
    pub fn damage(&self) -> i32 {
        let value = if self.is_empty() {
            0
        } else {
            self.damage.unwrap_or(0)
        };
        value.max(0).min(self.max_damage())
    }
    /// Sets the damage, clamped.
    pub fn set_damage(&mut self, value: i32) {
        self.damage = Some(value.max(0).min(self.max_damage()));
    }
    /// Whether it can take damage.
    pub fn is_damageable(&self) -> bool {
        !self.is_empty() && self.max_damage.is_some() && !self.unbreakable && self.damage.is_some()
    }
    /// Whether it has any.
    pub fn is_damaged(&self) -> bool {
        self.is_damageable() && self.damage() > 0
    }
    /// Whether the next hit is past its end.
    pub fn is_broken(&self) -> bool {
        self.is_damageable() && self.damage() >= self.max_damage()
    }
    /// Whether one more damage breaks it.
    pub fn next_damage_will_break(&self) -> bool {
        self.is_damageable() && self.damage() >= self.max_damage().wrapping_sub(1)
    }
    /// Adds to the count, wrapping.
    pub fn grow(&mut self, amount: i32) {
        self.count = self.count().wrapping_add(amount);
    }
    /// Takes from it.
    pub fn shrink(&mut self, amount: i32) {
        self.grow(amount.wrapping_neg());
    }
}

/// Storage operations used by the native durability algorithm. Component-backed
/// implementations can preserve patch mutations and errors at each write.
pub trait DurabilityStorage: Clone {
    /// Its error.
    type Error;
    /// Whether it can take damage.
    fn is_damageable(&self) -> bool;
    /// How damaged it is.
    fn damage(&self) -> i32;
    /// The most it takes.
    fn max_damage(&self) -> i32;
    /// Sets the damage.
    fn set_damage(&mut self, value: i32) -> Result<(), Self::Error>;
    /// Whether it is broken.
    fn is_broken(&self) -> bool;
    /// Takes from its count.
    fn shrink(&mut self, amount: i32);
}
impl DurabilityStorage for DurabilityStack {
    type Error = std::convert::Infallible;
    fn is_damageable(&self) -> bool {
        self.is_damageable()
    }
    fn damage(&self) -> i32 {
        self.damage()
    }
    fn max_damage(&self) -> i32 {
        self.max_damage()
    }
    fn set_damage(&mut self, value: i32) -> Result<(), Self::Error> {
        self.set_damage(value);
        Ok(())
    }
    fn is_broken(&self) -> bool {
        self.is_broken()
    }
    fn shrink(&mut self, amount: i32) {
        self.shrink(amount);
    }
}
/// What durability changes ask of the world.
pub trait DurabilityWorld {
    /// Its error.
    type Error;
    /// A stack handle.
    type Stack: DurabilityStorage;
    /// Maps a storage error to the world error.
    fn storage_error(error: <Self::Stack as DurabilityStorage>::Error) -> Self::Error;
    /// Whether the stack has infinite materials.
    fn infinite_materials(&mut self, stack: &mut Self::Stack) -> Result<bool, Self::Error>;
    /// Positive durability changes pass through the enchantment float pipeline,
    /// including when the stack has no enchantments.
    fn process_enchantments(
        &mut self,
        stack: &mut Self::Stack,
        amount: i32,
    ) -> Result<i32, Self::Error>;
    /// Called when durability changed.
    fn durability_changed(
        &mut self,
        stack: &mut Self::Stack,
        damage: i32,
    ) -> Result<(), Self::Error>;
    /// Called after shrinking the original stack, with the pre-shrink copy.
    fn broken(&mut self, stack: &mut Self::Stack, copy: Self::Stack) -> Result<(), Self::Error>;
}

/// The change with no enchantments: through a float and back.
pub fn unenchanted_change(amount: i32) -> i32 {
    (amount as f32) as i32
}

/// The durability change after materials and enchantments.
pub fn process_change<W: DurabilityWorld>(
    stack: &mut W::Stack,
    world: &mut W,
    amount: i32,
    server_player: bool,
) -> Result<i32, W::Error> {
    if !stack.is_damageable() || (server_player && world.infinite_materials(stack)?) {
        return Ok(0);
    }
    if amount > 0 {
        world.process_enchantments(stack, amount)
    } else {
        Ok(amount)
    }
}

/// Damages a stack, breaking it if it runs out.
pub fn apply_damage<W: DurabilityWorld>(
    stack: &mut W::Stack,
    world: &mut W,
    damage: i32,
    server_player: bool,
) -> Result<(), W::Error> {
    apply_damage_with_break_callback(stack, world, damage, server_player, true)
}

fn apply_damage_with_break_callback<W: DurabilityWorld>(
    stack: &mut W::Stack,
    world: &mut W,
    damage: i32,
    server_player: bool,
    notify_break: bool,
) -> Result<(), W::Error> {
    if server_player {
        world.durability_changed(stack, damage)?;
    }
    stack.set_damage(damage).map_err(W::storage_error)?;
    if stack.is_broken() {
        let copy = stack.clone();
        stack.shrink(1);
        if notify_break {
            world.broken(stack, copy)?;
        }
    }
    Ok(())
}

/// The server-level overload; callers supply the already selected player kind.
pub fn hurt_and_break<W: DurabilityWorld>(
    stack: &mut W::Stack,
    world: &mut W,
    amount: i32,
    server_player: bool,
) -> Result<(), W::Error> {
    let amount = process_change(stack, world, amount, server_player)?;
    if amount != 0 {
        let damage = stack.damage().wrapping_add(amount);
        apply_damage(stack, world, damage, server_player)?;
    }
    Ok(())
}

/// The body after the server-player/level checks of hurtWithoutBreaking.
pub fn hurt_without_breaking<W: DurabilityWorld>(
    stack: &mut W::Stack,
    world: &mut W,
    amount: i32,
) -> Result<(), W::Error> {
    let amount = process_change(stack, world, amount, true)?;
    if amount != 0 {
        let damage = stack
            .damage()
            .wrapping_add(amount)
            .min(stack.max_damage().wrapping_sub(1));
        apply_damage_with_break_callback(stack, world, damage, true, false)?;
    }
    Ok(())
}
