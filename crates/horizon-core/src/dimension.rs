#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// One of the game's dimensions.
pub enum Dimension {
    /// The overworld.
    Overworld,
    /// The Nether.
    Nether,
    /// The End.
    End,
    /// A level past vanilla's three, from a data pack or a mod.
    Custom(LevelKey),
}

use crate::LevelKey;
impl Dimension {
    /// The level key of this dimension.
    pub fn key(self) -> LevelKey {
        match self {
            Self::Overworld => LevelKey::OVERWORLD,
            Self::Nether => LevelKey::NETHER,
            Self::End => LevelKey::END,
            Self::Custom(key) => key,
        }
    }

    /// The dimension of a level key.
    pub fn of_level(key: LevelKey) -> Self {
        match key {
            LevelKey::OVERWORLD => Self::Overworld,
            LevelKey::NETHER => Self::Nether,
            LevelKey::END => Self::End,
            _ => Self::Custom(key),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_keys_round_trip_to_their_dimensions() {
        let custom = LevelKey::parse("test:sky_islands").unwrap();
        for dimension in [
            Dimension::Overworld,
            Dimension::Nether,
            Dimension::End,
            Dimension::Custom(custom),
        ] {
            assert_eq!(Dimension::of_level(dimension.key()), dimension);
        }
    }
}
