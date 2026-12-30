//! Begin using a held stack, retaining native callback and flag ordering.
use crate::item_use_lifecycle::{UseLifecycleWorld, UseState};
/// What starting to use a stack asks of the world.
pub trait StartUseWorld: UseLifecycleWorld {
    /// The item's use duration in ticks.
    fn duration(
        &mut self,
        s: &mut UseState<Self::Item>,
        item: Self::Item,
    ) -> Result<i32, Self::Error>;
    /// Sends the held item's equipment change for the hand.
    fn synchronize_equipment(
        &mut self,
        s: &mut UseState<Self::Item>,
        level: Self::Level,
        hand: Self::Hand,
        item: Self::Item,
    ) -> Result<(), Self::Error>;
    /// Whether the hand is the off hand.
    fn is_off_hand(&self, hand: Self::Hand) -> bool;
    /// Records whether the use is in the off hand.
    fn set_off_hand_flag(
        &mut self,
        s: &mut UseState<Self::Item>,
        off: bool,
    ) -> Result<(), Self::Error>;
    /// Starts the vibration for using the item.
    fn start_vibration(
        &mut self,
        s: &mut UseState<Self::Item>,
        item: Self::Item,
    ) -> Result<(), Self::Error>;
    /// Whether the item is a kinetic weapon.
    fn has_kinetic_weapon(&self, item: Self::Item) -> bool;
    /// Clears a kinetic weapon's recent enemies when its use starts.
    fn reset_recent_kinetic_enemies(&mut self, s: &mut UseState<Self::Item>);
}
/// Begins using the held stack, in vanilla's callback and flag order.
pub fn start<W: StartUseWorld>(
    w: &mut W,
    s: &mut UseState<W::Item>,
    hand: W::Hand,
) -> Result<(), W::Error> {
    let item = w.hand_item(s, hand)?;
    if w.is_empty(item.clone()) || w.using_item(s)? {
        return Ok(());
    }
    s.item = item.clone();
    s.remaining = w.duration(s, item)?;
    let level = w.level(s)?;
    if !w.is_client(s, level)? {
        let level = w.level(s)?;
        w.synchronize_equipment(s, level, hand, s.item.clone())?;
        w.set_using_flag(s, true)?;
        let off = w.is_off_hand(hand);
        w.set_off_hand_flag(s, off)?;
        w.start_vibration(s, s.item.clone())?;
        if w.has_kinetic_weapon(s.item.clone()) {
            w.reset_recent_kinetic_enemies(s);
        }
    }
    Ok(())
}
