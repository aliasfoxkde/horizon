//! Entity, living and player damage-immunity predicate ordering.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// A source tag immunity checks.
pub enum ImmunityTag {
    /// It ignores invulnerability.
    BypassesInvulnerability,
    /// It burns.
    /// Burning.
    Fire,
    /// It falls.
    /// Falling.
    Fall,
    /// It drowns.
    Drowning,
    /// It freezes.
    Freezing,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// The damage rules that can be switched off.
pub enum DamageRule {
    /// Drowning.
    Drowning,
    /// Falling.
    Fall,
    /// Fire.
    Fire,
    /// Freezing.
    Freeze,
}
/// What immunity checks ask of the world.
pub trait ImmunityWorld {
    /// Its error.
    type Error;
    /// Whether it is removed.
    fn removed(&self) -> bool;
    /// Whether it is permanently invulnerable.
    fn permanently_invulnerable(&mut self) -> Result<bool, Self::Error>;
    /// Whether it is temporarily so.
    fn temporarily_invulnerable(&mut self) -> Result<bool, Self::Error>;
    /// Whether it is invulnerable.
    fn invulnerable(&mut self) -> Result<bool, Self::Error> {
        entity_invulnerable(self)
    }
    /// Whether the source carries a tag.
    fn tag(&mut self, tag: ImmunityTag) -> Result<bool, Self::Error>;
    /// Whether a creative player caused it.
    fn creative_source(&mut self) -> Result<bool, Self::Error>;
    /// Whether it is immune to fire.
    fn fire_immune(&mut self) -> Result<bool, Self::Error>;
    /// Whether it is immune to falls.
    fn fall_immune(&mut self) -> Result<bool, Self::Error>;
    /// Whether an enchantment protects it.
    fn enchantment_immunity(&mut self) -> Result<bool, Self::Error>;
    /// Whether a damage rule is on.
    fn damage_rule(&mut self, rule: DamageRule) -> Result<bool, Self::Error>;
    /// Whether it is changing dimension.
    fn changing_dimension(&mut self) -> Result<bool, Self::Error>;
    /// Whether an ender pearl moved it.
    fn ender_pearl(&mut self) -> Result<bool, Self::Error>;
    /// Whether its chunk is loaded on the client.
    fn client_loaded(&mut self) -> Result<bool, Self::Error>;
    /// Allow the server to override the vanilla per-source immunity decision.
    fn invulnerability_check(&mut self, vanilla: bool) -> Result<bool, Self::Error> {
        Ok(vanilla)
    }
}
/// Whether it ignores damage right now.
pub fn entity_invulnerable<W: ImmunityWorld + ?Sized>(w: &mut W) -> Result<bool, W::Error> {
    Ok(w.permanently_invulnerable()? || w.temporarily_invulnerable()?)
}
/// The base immunity, after the server override.
pub fn base_immunity<W: ImmunityWorld + ?Sized>(w: &mut W) -> Result<bool, W::Error> {
    let vanilla = vanilla_base_immunity(w)?;
    w.invulnerability_check(vanilla)
}

fn vanilla_base_immunity<W: ImmunityWorld + ?Sized>(w: &mut W) -> Result<bool, W::Error> {
    if w.removed() {
        return Ok(true);
    }
    if w.invulnerable()? && !w.tag(ImmunityTag::BypassesInvulnerability)? && !w.creative_source()? {
        return Ok(true);
    }
    if w.tag(ImmunityTag::Fire)? && w.fire_immune()? {
        return Ok(true);
    }
    Ok(w.tag(ImmunityTag::Fall)? && w.fall_immune()?)
}
/// A living entity's.
pub fn living_immunity<W: ImmunityWorld + ?Sized>(w: &mut W) -> Result<bool, W::Error> {
    Ok(base_immunity(w)? || w.enchantment_immunity()?)
}
/// A player's.
pub fn player_immunity<W: ImmunityWorld + ?Sized>(w: &mut W) -> Result<bool, W::Error> {
    if living_immunity(w)? {
        return Ok(true);
    }
    for (tag, rule) in [
        (ImmunityTag::Drowning, DamageRule::Drowning),
        (ImmunityTag::Fall, DamageRule::Fall),
        (ImmunityTag::Fire, DamageRule::Fire),
        (ImmunityTag::Freezing, DamageRule::Freeze),
    ] {
        if w.tag(tag)? {
            return Ok(!w.damage_rule(rule)?);
        }
    }
    Ok(false)
}
/// A server player's, including dimension changes.
pub fn server_player_immunity<W: ImmunityWorld + ?Sized>(w: &mut W) -> Result<bool, W::Error> {
    Ok(player_immunity(w)?
        || (w.changing_dimension()? && !w.ender_pearl()?)
        || !w.client_loaded()?)
}
