//! Living item-use lifecycle ordering over stable item-stack handles.
#[derive(Clone, Copy, Debug)]
/// An item being used.
pub struct UseState<I> {
    /// The stack used.
    pub item: I,
    /// Ticks left.
    pub remaining: i32,
    /// Whether wind-charged enemies were near.
    pub has_recent_kinetic_enemies: bool,
}
/// What the use lifecycle asks of the world.
pub trait UseLifecycleWorld: Sized {
    /// Its error.
    type Error;
    /// An item handle.
    type Item: Clone + Eq;
    /// A hand.
    type Hand: Copy;
    /// A level handle.
    type Level: Copy;
    /// The empty item.
    fn empty_item(&self) -> Self::Item;
    /// Whether an item is empty.
    fn is_empty(&self, item: Self::Item) -> bool;
    /// Whether two handles are the same item type.
    fn same_item_type(&self, a: Self::Item, b: Self::Item) -> bool;
    /// Whether an item is being used.
    fn using_item(&mut self, s: &mut UseState<Self::Item>) -> Result<bool, Self::Error>;
    /// The hand using it.
    fn used_hand(&mut self, s: &mut UseState<Self::Item>) -> Result<Self::Hand, Self::Error>;
    /// The item in a hand.
    fn hand_item(
        &mut self,
        s: &mut UseState<Self::Item>,
        hand: Self::Hand,
    ) -> Result<Self::Item, Self::Error>;
    /// Sets the item in a hand.
    fn set_hand_item(
        &mut self,
        s: &mut UseState<Self::Item>,
        hand: Self::Hand,
        item: Self::Item,
    ) -> Result<(), Self::Error>;
    /// The level.
    fn level(&mut self, s: &mut UseState<Self::Item>) -> Result<Self::Level, Self::Error>;
    /// Whether this side is the client.
    fn is_client(
        &mut self,
        s: &mut UseState<Self::Item>,
        level: Self::Level,
    ) -> Result<bool, Self::Error>;
    /// How long is left.
    fn remaining_ticks(&mut self, s: &mut UseState<Self::Item>) -> Result<i32, Self::Error>;
    /// Ticks the item itself.
    fn item_tick(
        &mut self,
        s: &mut UseState<Self::Item>,
        item: Self::Item,
        level: Self::Level,
        remaining: i32,
    ) -> Result<(), Self::Error>;
    /// Whether releasing runs its behavior.
    fn use_on_release(
        &mut self,
        s: &mut UseState<Self::Item>,
        item: Self::Item,
    ) -> Result<bool, Self::Error>;
    /// Runs the release behavior.
    fn release_item(
        &mut self,
        s: &mut UseState<Self::Item>,
        item: Self::Item,
        level: Self::Level,
        remaining: i32,
    ) -> Result<(), Self::Error>;
    /// Finishes it, returning the resulting stack.
    fn finish_item(
        &mut self,
        s: &mut UseState<Self::Item>,
        item: Self::Item,
        level: Self::Level,
    ) -> Result<Self::Item, Self::Error>;
    /// Sets whether it is in use.
    fn set_using_flag(
        &mut self,
        s: &mut UseState<Self::Item>,
        using: bool,
    ) -> Result<(), Self::Error>;
    /// Ends its vibration.
    fn finish_vibration(
        &mut self,
        s: &mut UseState<Self::Item>,
        item: Self::Item,
    ) -> Result<(), Self::Error>;
    /// Updates the held item.
    fn update_using_item(
        &mut self,
        s: &mut UseState<Self::Item>,
        item: Self::Item,
    ) -> Result<(), Self::Error> {
        update(self, s, item)
    }
    /// Completes it.
    fn complete_using_item(&mut self, s: &mut UseState<Self::Item>) -> Result<(), Self::Error> {
        complete(self, s)
    }
    /// Releases it.
    fn release_using_item(&mut self, s: &mut UseState<Self::Item>) -> Result<(), Self::Error> {
        release(self, s)
    }
    /// Stops it.
    fn stop_using_item(&mut self, s: &mut UseState<Self::Item>) -> Result<(), Self::Error> {
        stop(self, s)
    }
}
/// Advances a use by one tick.
pub fn tick<W: UseLifecycleWorld>(w: &mut W, s: &mut UseState<W::Item>) -> Result<(), W::Error> {
    if w.using_item(s)? {
        let hand = w.used_hand(s)?;
        let held = w.hand_item(s, hand)?;
        if w.same_item_type(held.clone(), s.item.clone()) {
            let hand = w.used_hand(s)?;
            s.item = w.hand_item(s, hand)?;
            w.update_using_item(s, s.item.clone())?;
        } else {
            w.stop_using_item(s)?;
        }
    }
    Ok(())
}
/// Runs the item's tick and finishes it when its time is up.
pub fn update<W: UseLifecycleWorld>(
    w: &mut W,
    s: &mut UseState<W::Item>,
    item: W::Item,
) -> Result<(), W::Error> {
    let level = w.level(s)?;
    let remaining = w.remaining_ticks(s)?;
    w.item_tick(s, item.clone(), level, remaining)?;
    s.remaining = s.remaining.wrapping_sub(1);
    if s.remaining == 0 {
        let level = w.level(s)?;
        if !w.is_client(s, level)? && !w.use_on_release(s, item)? {
            w.complete_using_item(s)?;
        }
    }
    Ok(())
}
/// Finishes a use, applying its result.
pub fn complete<W: UseLifecycleWorld>(
    w: &mut W,
    s: &mut UseState<W::Item>,
) -> Result<(), W::Error> {
    let level = w.level(s)?;
    if w.is_client(s, level)? && !w.using_item(s)? {
        return Ok(());
    }
    let hand = w.used_hand(s)?;
    let original = s.item.clone();
    if original != w.hand_item(s, hand)? {
        w.release_using_item(s)?;
        return Ok(());
    }
    if !w.is_empty(s.item.clone()) && w.using_item(s)? {
        let item = s.item.clone();
        let level = w.level(s)?;
        let result = w.finish_item(s, item, level)?;
        if result != s.item {
            w.set_hand_item(s, hand, result)?;
        }
        w.stop_using_item(s)?;
    }
    Ok(())
}
/// Releases a use, running the release behavior.
pub fn release<W: UseLifecycleWorld>(w: &mut W, s: &mut UseState<W::Item>) -> Result<(), W::Error> {
    let hand = w.used_hand(s)?;
    let held = w.hand_item(s, hand)?;
    if !w.is_empty(s.item.clone()) && w.same_item_type(held.clone(), s.item.clone()) {
        s.item = held;
        let item = s.item.clone();
        let level = w.level(s)?;
        let remaining = w.remaining_ticks(s)?;
        w.release_item(s, item, level, remaining)?;
        if w.use_on_release(s, s.item.clone())? {
            tick(w, s)?;
        }
    }
    w.stop_using_item(s)
}
/// Stops a use without a release behavior.
pub fn stop<W: UseLifecycleWorld>(w: &mut W, s: &mut UseState<W::Item>) -> Result<(), W::Error> {
    let level = w.level(s)?;
    if !w.is_client(s, level)? {
        let using = w.using_item(s)?;
        s.has_recent_kinetic_enemies = false;
        w.set_using_flag(s, false)?;
        if using {
            w.finish_vibration(s, s.item.clone())?;
        }
    }
    s.item = w.empty_item();
    s.remaining = 0;
    Ok(())
}
