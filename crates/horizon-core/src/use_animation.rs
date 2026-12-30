#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
/// How an item is animated while used.
pub enum UseAnimation {
    #[default]
    /// Not animated.
    None,
    /// Eaten.
    Eat,
    /// Drunk.
    Drink,
    /// Held like a block.
    Block,
    /// Drawn like a bow.
    Bow,
    /// Held like a trident.
    Trident,
    /// Drawn like a crossbow.
    Crossbow,
    /// Raised like a spyglass.
    Spyglass,
    /// Blown like a horn.
    TootHorn,
    /// Brushed.
    Brush,
    /// Opened like a bundle.
    Bundle,
    /// Leveled like a spear.
    Spear,
}
