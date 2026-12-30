#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
/// Where a piece of equipment is worn or held.
pub enum EquipmentSlot {
    /// The main hand.
    MainHand,
    /// The off hand.
    OffHand,
    /// The feet.
    Feet,
    /// The legs.
    Legs,
    /// The chest.
    Chest,
    /// The head.
    Head,
    /// A mount's body.
    Body,
    /// A mount's saddle.
    Saddle,
}
impl EquipmentSlot {
    /// Every slot.
    pub const ALL: [Self; 8] = [
        Self::MainHand,
        Self::OffHand,
        Self::Feet,
        Self::Legs,
        Self::Chest,
        Self::Head,
        Self::Body,
        Self::Saddle,
    ];
    /// Its inventory index, if it has one.
    pub fn inventory_slot(self) -> Option<usize> {
        match self {
            Self::MainHand => None,
            Self::OffHand => Some(40),
            Self::Feet => Some(36),
            Self::Legs => Some(37),
            Self::Chest => Some(38),
            Self::Head => Some(39),
            Self::Body => Some(41),
            Self::Saddle => Some(42),
        }
    }
    /// The slot of an inventory index.
    pub fn from_inventory_slot(index: i32) -> Option<Self> {
        match index {
            36 => Some(Self::Feet),
            37 => Some(Self::Legs),
            38 => Some(Self::Chest),
            39 => Some(Self::Head),
            40 => Some(Self::OffHand),
            41 => Some(Self::Body),
            42 => Some(Self::Saddle),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inventory_indexes_map_back_to_their_slots() {
        for slot in EquipmentSlot::ALL {
            if let Some(index) = slot.inventory_slot() {
                assert_eq!(EquipmentSlot::from_inventory_slot(index as i32), Some(slot));
            }
        }
        assert_eq!(EquipmentSlot::MainHand.inventory_slot(), None);
        assert_eq!(EquipmentSlot::from_inventory_slot(0), None);
    }
}
