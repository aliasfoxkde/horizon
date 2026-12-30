//! Item cooldown storage with native hash-map expiry order and callback prefixes.
use horizon_core::java_hash_map::{CursorError, JavaHashMap, JavaKey};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// One cooldown's ticks.
pub struct CooldownInstance {
    /// When it started.
    pub start: i32,
    /// When it ends.
    pub end: i32,
}
/// Every cooldown of one player.
pub struct ItemCooldowns<K> {
    /// The current tick.
    pub tick_count: i32,
    entries: JavaHashMap<K, CooldownInstance>,
}
/// Told when cooldowns start and end.
pub trait Observer<K: JavaKey + Clone> {
    /// Its error.
    type Error;
    /// Told when one starts.
    fn started(
        &mut self,
        cooldowns: &mut ItemCooldowns<K>,
        group: K,
        duration: i32,
    ) -> Result<(), Self::Error>;
    /// Told when one ends.
    fn ended(&mut self, cooldowns: &mut ItemCooldowns<K>, group: K) -> Result<(), Self::Error>;
}
#[derive(Debug)]
/// Why ticking failed.
pub enum TickError<E> {
    /// The entry iterator failed.
    Iterator(CursorError),
    /// The observer failed.
    Observer(E),
}
impl<K: JavaKey + Clone> Default for ItemCooldowns<K> {
    fn default() -> Self {
        Self {
            tick_count: 0,
            entries: JavaHashMap::default(),
        }
    }
}
impl<K: JavaKey + Clone> ItemCooldowns<K> {
    /// Every cooldown, in Java's order.
    pub fn entries(&self) -> impl Iterator<Item = (&K, &CooldownInstance)> {
        self.entries.entries()
    }
    /// How much of a cooldown is left, from 0 to 1.
    pub fn percent(&self, group: &K, partial_tick: f32) -> f32 {
        let Some(instance) = self.entries.get(group) else {
            return 0.0;
        };
        let duration = instance.end.wrapping_sub(instance.start) as f32;
        let remaining = instance.end as f32 - (self.tick_count as f32 + partial_tick);
        (remaining / duration).clamp(0.0, 1.0)
    }
    /// Whether a group is cooling down.
    pub fn is_on_cooldown(&self, group: &K) -> bool {
        self.percent(group, 0.0) > 0.0
    }
    /// Starts a cooldown, replacing one that runs longer.
    pub fn add<O: Observer<K>>(
        &mut self,
        group: K,
        duration: i32,
        observer: &mut O,
    ) -> Result<(), O::Error> {
        self.entries.put(
            group.clone(),
            CooldownInstance {
                start: self.tick_count,
                end: self.tick_count.wrapping_add(duration),
            },
        );
        observer.started(self, group, duration)
    }
    /// Ends a cooldown early.
    pub fn remove<O: Observer<K>>(&mut self, group: K, observer: &mut O) -> Result<(), O::Error> {
        self.entries.remove(&group);
        observer.ended(self, group)
    }
    /// Advances a tick, expiring what ended.
    pub fn tick<O: Observer<K>>(&mut self, observer: &mut O) -> Result<(), TickError<O::Error>> {
        self.tick_count = self.tick_count.wrapping_add(1);
        let mut cursor = self.entries.cursor();
        while cursor.has_next() {
            let (key, instance) = self
                .entries
                .next_entry(&mut cursor)
                .map_err(TickError::Iterator)?
                .unwrap();
            if instance.end <= self.tick_count {
                let key = key.clone();
                self.entries
                    .remove_current(&mut cursor)
                    .map_err(TickError::Iterator)?;
                observer.ended(self, key).map_err(TickError::Observer)?;
            }
        }
        Ok(())
    }
}
#[derive(Clone, Debug)]
/// A cooldown an item applies.
pub struct UseCooldown<K> {
    /// How long it lasts.
    pub seconds: f32,
    /// The group it shares, if any.
    pub group: Option<K>,
}
impl<K: PartialEq> PartialEq for UseCooldown<K> {
    fn eq(&self, other: &Self) -> bool {
        let bits = |v: f32| if v.is_nan() { 0x7fc00000 } else { v.to_bits() };
        bits(self.seconds) == bits(other.seconds) && self.group == other.group
    }
}
impl<K> UseCooldown<K> {
    /// Its length in ticks.
    pub fn ticks(&self) -> i32 {
        (self.seconds * 20.0) as i32
    }
}
/// The registered item identifier is fetched even when the component has a group.
pub fn group<K: Clone>(
    component: Option<&UseCooldown<K>>,
    item_identifier: impl FnOnce() -> K,
) -> K {
    let item = item_identifier();
    component.and_then(|c| c.group.clone()).unwrap_or(item)
}

/// The player query is a class test; retrieving its cooldown manager is virtual.
pub trait CooldownUser {
    /// The user's error.
    type Error;
    /// The item stack type.
    type Stack;
    /// The player's cooldown manager.
    type Manager;
    /// Whether the user is a player.
    fn is_player(&self) -> bool;
    /// The user's cooldown manager.
    fn cooldowns(&mut self) -> Result<Self::Manager, Self::Error>;
    /// Starts a cooldown of `ticks` ticks for the stack.
    fn add_cooldown(
        &mut self,
        manager: Self::Manager,
        stack: Self::Stack,
        ticks: i32,
    ) -> Result<(), Self::Error>;
}
impl<K> UseCooldown<K> {
    /// Applies the use cooldown to a player holding the stack.
    pub fn apply<W: CooldownUser>(&self, user: &mut W, stack: W::Stack) -> Result<(), W::Error> {
        if user.is_player() {
            let manager = user.cooldowns()?;
            user.add_cooldown(manager, stack, self.ticks())?;
        }
        Ok(())
    }
}
