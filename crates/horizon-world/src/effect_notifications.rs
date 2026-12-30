//! Base LivingEntity effect eligibility, attribute refresh and passenger updates.
use {
    crate::{
        active_effects::{ActiveEffects, EffectHooks},
        object_open_set::{CursorError, ObjectKey, ObjectOpenSet},
        status_effect::EffectInstance,
    },
    horizon_core::java_hash_map::JavaKey,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// An immunity an entity can have.
pub enum ImmunityTag {
    /// Immune to infested.
    Infested,
    /// Immune to oozing.
    Oozing,
    /// Immune to poison and regeneration.
    PoisonAndRegeneration,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// An effect an immunity restricts.
pub enum RestrictedEffect {
    /// Infested.
    Infested,
    /// Oozing.
    Oozing,
    /// Regeneration.
    Regeneration,
    /// Poison.
    Poison,
}
/// What effect eligibility asks of the world.
pub trait EligibilityWorld<H> {
    /// Its error.
    type Error;
    /// Whether the holder has an immunity.
    fn has_immunity_tag(
        &mut self,
        storage: &mut ActiveEffects<H>,
        tag: ImmunityTag,
    ) -> Result<bool, Self::Error>;
    /// Whether an effect is restricted by an immunity.
    fn is_restricted_effect(&self, effect: &H, kind: RestrictedEffect) -> bool;
}
/// Whether an effect instance may be added.
pub fn can_be_affected<H, W: EligibilityWorld<H>>(
    storage: &mut ActiveEffects<H>,
    instance: &EffectInstance<H>,
    world: &mut W,
) -> Result<bool, W::Error> {
    // These branches are exclusive, even when the actor belongs to several tags.
    if world.has_immunity_tag(storage, ImmunityTag::Infested)? {
        Ok(!world.is_restricted_effect(&instance.read().effect, RestrictedEffect::Infested))
    } else if world.has_immunity_tag(storage, ImmunityTag::Oozing)? {
        Ok(!world.is_restricted_effect(&instance.read().effect, RestrictedEffect::Oozing))
    } else if world.has_immunity_tag(storage, ImmunityTag::PoisonAndRegeneration)? {
        let data = instance.read();
        Ok(
            !world.is_restricted_effect(&data.effect, RestrictedEffect::Regeneration)
                && !world.is_restricted_effect(&data.effect, RestrictedEffect::Poison),
        )
    } else {
        Ok(true)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
/// An effect change sent to clients.
pub enum EffectPacket<H> {
    /// Adds or updates one.
    Update {
        /// The entity.
        entity: i32,
        /// The effect.
        effect: H,
        /// Its amplifier.
        amplifier: i32,
        /// How long it lasts.
        duration: i32,
        /// Its flags.
        flags: u8,
    },
    /// Removes one.
    Remove {
        /// The entity.
        entity: i32,
        /// The effect.
        effect: H,
    },
}
impl<H: Clone> EffectPacket<H> {
    /// An update from an instance.
    pub fn update(entity: i32, instance: &EffectInstance<H>, blend: bool) -> Self {
        let data = instance.read();
        Self::Update {
            entity,
            effect: data.effect.clone(),
            amplifier: data.details.amplifier,
            duration: data.details.duration,
            flags: u8::from(data.details.ambient)
                | (u8::from(data.details.visible) << 1)
                | (u8::from(data.details.show_icon) << 2)
                | (u8::from(blend) << 3),
        }
    }
}
/// Attribute maps, pending-update sets and connections are stable handles. A
/// callback may switch the actor's current handle without changing a captured one.
pub trait NotificationWorld<H: JavaKey + Clone>: EffectHooks<H> {
    /// The attribute map handle.
    type Attributes: Copy;
    /// The pending-update set handle.
    type UpdateSet: Copy;
    /// An attribute instance key.
    type AttributeInstance: ObjectKey + Clone;
    /// An attribute instance.
    type Attribute;
    /// A passenger handle.
    type Passenger: Copy;
    /// A connection handle.
    type Connection: Copy;
    /// The attribute map.
    fn attributes(
        &mut self,
        storage: &mut ActiveEffects<H>,
    ) -> Result<Self::Attributes, Self::Error>;
    /// Adds the effect's attribute modifiers.
    fn add_modifiers(
        &mut self,
        storage: &mut ActiveEffects<H>,
        effect: H,
        attributes: Self::Attributes,
        amplifier: i32,
    ) -> Result<(), Self::Error>;
    /// Removes the effect's attribute modifiers.
    fn remove_modifiers(
        &mut self,
        storage: &mut ActiveEffects<H>,
        effect: H,
        attributes: Self::Attributes,
    ) -> Result<(), Self::Error>;
    /// The pending attribute updates.
    fn pending_updates(
        &mut self,
        storage: &mut ActiveEffects<H>,
        attributes: Self::Attributes,
    ) -> Result<Self::UpdateSet, Self::Error>;
    /// Reads the update set.
    fn update_set(&self, set: Self::UpdateSet) -> &ObjectOpenSet<Self::AttributeInstance>;
    /// Mutably reads the update set.
    fn update_set_mut(
        &mut self,
        set: Self::UpdateSet,
    ) -> &mut ObjectOpenSet<Self::AttributeInstance>;
    /// Maps a cursor error to the world error.
    fn iterator_error(error: CursorError) -> Self::Error;
    /// None preserves a native null member's failure at getAttribute.
    fn attribute_of(
        &mut self,
        storage: &mut ActiveEffects<H>,
        instance: Option<Self::AttributeInstance>,
    ) -> Result<Self::Attribute, Self::Error>;
    /// Marks the attribute updated.
    fn attribute_updated(
        &mut self,
        storage: &mut ActiveEffects<H>,
        attribute: Self::Attribute,
    ) -> Result<(), Self::Error>;
    /// Entity.getPassengers is final and returns its current immutable list.
    fn passengers(&self) -> Vec<Self::Passenger>;
    /// Whether the passenger is a server-side player.
    fn is_server_player(&self, passenger: Self::Passenger) -> bool;
    /// Direct ServerPlayer.connection field access before the virtual getId call.
    fn connection(&self, passenger: Self::Passenger) -> Self::Connection;
    /// The entity id.
    fn entity_id(&mut self, storage: &mut ActiveEffects<H>) -> Result<i32, Self::Error>;
    /// Sends an effect packet over the connection.
    fn send_packet(
        &mut self,
        storage: &mut ActiveEffects<H>,
        connection: Self::Connection,
        packet: EffectPacket<H>,
    ) -> Result<(), Self::Error>;
    /// Sends the effect to passengers.
    fn send_effect_to_passengers(
        &mut self,
        storage: &mut ActiveEffects<H>,
        instance: &EffectInstance<H>,
    ) -> Result<(), Self::Error>
    where
        Self: Sized,
    {
        send_to_passengers(storage, instance, self)
    }
}
/// Sends an effect change to an entity's passengers.
pub fn send_to_passengers<H: JavaKey + Clone, W: NotificationWorld<H>>(
    storage: &mut ActiveEffects<H>,
    instance: &EffectInstance<H>,
    world: &mut W,
) -> Result<(), W::Error> {
    for passenger in world.passengers() {
        if world.is_server_player(passenger) {
            let connection = world.connection(passenger);
            let entity = world.entity_id(storage)?;
            let packet = EffectPacket::update(entity, instance, false);
            world.send_packet(storage, connection, packet)?;
        }
    }
    Ok(())
}
/// Refreshes the attributes an effect changed.
pub fn refresh_attributes<H: JavaKey + Clone, W: NotificationWorld<H>>(
    storage: &mut ActiveEffects<H>,
    world: &mut W,
) -> Result<(), W::Error> {
    let attributes = world.attributes(storage)?;
    let updates = world.pending_updates(storage, attributes)?;
    let mut cursor = world.update_set(updates).cursor();
    while cursor.has_next() {
        let instance = world
            .update_set(updates)
            .next(&mut cursor)
            .map_err(W::iterator_error)?;
        let attribute = world.attribute_of(storage, instance)?;
        world.attribute_updated(storage, attribute)?;
    }
    world.update_set_mut(updates).clear();
    Ok(())
}
/// Runs the notifications of an added effect.
pub fn on_added<H: JavaKey + Clone, W: NotificationWorld<H>>(
    storage: &mut ActiveEffects<H>,
    instance: &EffectInstance<H>,
    world: &mut W,
) -> Result<(), W::Error> {
    let level = world.level(storage)?;
    if !world.is_client(storage, level)? {
        storage.dirty = true;
        let effect = instance.read().effect.clone();
        let attributes = world.attributes(storage)?;
        let amplifier = instance.read().details.amplifier;
        world.add_modifiers(storage, effect, attributes, amplifier)?;
        world.send_effect_to_passengers(storage, instance)?;
    }
    Ok(())
}
/// Of an updated one.
pub fn on_updated<H: JavaKey + Clone, W: NotificationWorld<H>>(
    storage: &mut ActiveEffects<H>,
    instance: &EffectInstance<H>,
    reapply: bool,
    world: &mut W,
) -> Result<(), W::Error> {
    let level = world.level(storage)?;
    if world.is_client(storage, level)? {
        return Ok(());
    }
    storage.dirty = true;
    if reapply {
        let effect = instance.read().effect.clone();
        let attributes = world.attributes(storage)?;
        world.remove_modifiers(storage, effect.clone(), attributes)?;
        let attributes = world.attributes(storage)?;
        let amplifier = instance.read().details.amplifier;
        world.add_modifiers(storage, effect, attributes, amplifier)?;
        refresh_attributes(storage, world)?;
    }
    world.send_effect_to_passengers(storage, instance)
}
/// Of a removed one.
pub fn on_removed<H: JavaKey + Clone, W: NotificationWorld<H>>(
    storage: &mut ActiveEffects<H>,
    instances: &[EffectInstance<H>],
    world: &mut W,
) -> Result<(), W::Error> {
    let level = world.level(storage)?;
    if world.is_client(storage, level)? {
        return Ok(());
    }
    storage.dirty = true;
    for instance in instances {
        let effect = instance.read().effect.clone();
        let attributes = world.attributes(storage)?;
        world.remove_modifiers(storage, effect, attributes)?;
        for passenger in world.passengers() {
            if world.is_server_player(passenger) {
                let connection = world.connection(passenger);
                let entity = world.entity_id(storage)?;
                let effect = instance.read().effect.clone();
                world.send_packet(storage, connection, EffectPacket::Remove { entity, effect })?;
            }
        }
    }
    refresh_attributes(storage, world)
}
