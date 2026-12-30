//! Independent visibility requests from `shaders.properties`.

use crate::Properties;

/// Geometry supplied to a shader pack. Only explicit `false` disables a part; absent or
/// unrecognized values preserve Horizon's existing draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SkyVisibility {
    /// Whether the sky is drawn.
    pub sky: bool,
    /// Whether the stars are drawn.
    pub stars: bool,
    /// Whether the sun is drawn.
    pub sun: bool,
    /// Whether the moon is drawn.
    pub moon: bool,
}

impl Default for SkyVisibility {
    fn default() -> Self {
        Self {
            sky: true,
            stars: true,
            sun: true,
            moon: true,
        }
    }
}

impl SkyVisibility {
    /// The visibility a pack's properties ask for.
    pub fn parse(properties: &Properties) -> Self {
        let enabled = |name| {
            properties
                .get(name)
                .is_none_or(|value| value.trim() != "false")
        };
        Self {
            sky: enabled("sky"),
            stars: enabled("stars"),
            sun: enabled("sun"),
            moon: enabled("moon"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Macros;

    #[test]
    fn only_an_explicit_false_disables_a_part() {
        let p = Properties::parse("sky=false\nstars=maybe\nsun=TRUE\n", &Macros::standard());
        let v = SkyVisibility::parse(&p);
        assert!(!v.sky);
        assert!(v.stars, "an unrecognized value keeps the draw");
        assert!(v.sun, "only lowercase false disables");
        assert!(v.moon, "absent keeps the draw");
        assert_eq!(
            SkyVisibility::default(),
            SkyVisibility {
                sky: true,
                stars: true,
                sun: true,
                moon: true,
            }
        );
    }
}
