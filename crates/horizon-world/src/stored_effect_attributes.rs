//! Effect modifier dispatch bound to a captured attribute map and its instances.
use crate::{
    attribute_map::AttributeMap,
    attributes::Modifier,
    effect_attribute_modifiers::{self as effects, Definitions, ModifierWorld},
    object_open_set::ObjectKey,
};

/// What effect attributes ask of the world.
pub trait AttributeAccess<H: ObjectKey + Clone, I: ObjectKey + Clone> {
    /// Its error.
    type Error;
    /// Supplier creation receives the actual map, including pending queues,
    /// before the new instance is inserted into its lookup collection.
    fn create_instance(
        &mut self,
        definitions: &mut Definitions<H>,
        map: &mut AttributeMap<H, I>,
        attribute: Option<H>,
    ) -> Result<Option<I>, Self::Error>;
    /// Gets or creates the instance for the attribute.
    fn get_instance(
        &mut self,
        definitions: &mut Definitions<H>,
        map: &mut AttributeMap<H, I>,
        attribute: Option<H>,
    ) -> Result<Option<I>, Self::Error> {
        map.get_instance(attribute, |map, key| {
            self.create_instance(definitions, map, key)
        })
    }
    /// Removes the modifier with the id.
    fn remove_modifier(
        &mut self,
        definitions: &mut Definitions<H>,
        map: &mut AttributeMap<H, I>,
        instance: &I,
        id: &str,
    ) -> Result<(), Self::Error>;
    /// Adds a permanent modifier.
    fn add_permanent(
        &mut self,
        definitions: &mut Definitions<H>,
        map: &mut AttributeMap<H, I>,
        instance: &I,
        modifier: Modifier,
    ) -> Result<(), Self::Error>;
}
/// The caller captures this map before dispatching the effect's modifier body.
/// Instance methods continue to receive it after lookup membership changes.
pub struct StoredAttributes<'a, H, I, W> {
    /// The attribute map.
    pub map: &'a mut AttributeMap<H, I>,
    /// The world.
    pub world: &'a mut W,
}
impl<H: ObjectKey + Clone, I: ObjectKey + Clone, W: AttributeAccess<H, I>> ModifierWorld<H>
    for StoredAttributes<'_, H, I, W>
{
    type Instance = I;
    type Error = W::Error;
    fn get_instance(
        &mut self,
        definitions: &mut Definitions<H>,
        attribute: Option<H>,
    ) -> Result<Option<I>, Self::Error> {
        self.world.get_instance(definitions, self.map, attribute)
    }
    fn remove_modifier(
        &mut self,
        definitions: &mut Definitions<H>,
        instance: &I,
        id: &str,
    ) -> Result<(), Self::Error> {
        self.world
            .remove_modifier(definitions, self.map, instance, id)
    }
    fn add_permanent(
        &mut self,
        definitions: &mut Definitions<H>,
        instance: &I,
        modifier: Modifier,
    ) -> Result<(), Self::Error> {
        self.world
            .add_permanent(definitions, self.map, instance, modifier)
    }
}
/// Adds an effect's attribute modifiers.
pub fn add<H: ObjectKey + Clone, I: ObjectKey + Clone, W: AttributeAccess<H, I>>(
    definitions: &mut Definitions<H>,
    map: &mut AttributeMap<H, I>,
    world: &mut W,
    amplifier: i32,
) -> Result<(), effects::Error<W::Error>> {
    effects::add_modifiers(definitions, &mut StoredAttributes { map, world }, amplifier)
}
/// Removes them.
pub fn remove<H: ObjectKey + Clone, I: ObjectKey + Clone, W: AttributeAccess<H, I>>(
    definitions: &mut Definitions<H>,
    map: &mut AttributeMap<H, I>,
    world: &mut W,
) -> Result<(), effects::Error<W::Error>> {
    effects::remove_modifiers(definitions, &mut StoredAttributes { map, world })
}
