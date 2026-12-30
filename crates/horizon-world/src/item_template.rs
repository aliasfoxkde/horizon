//! Immutable item templates and strict stack validation. Template component
//! patches are interpreted against the current item prototype when used.
//! Component schemas supply typed size queries and contained-item validation.
use crate::{
    component_patch::{Patch, Prototype},
    item_stack_refs::{ItemStacks, StackRef},
    item_stack_storage::ItemStackData,
};
use std::{fmt, rc::Rc};

/// What a template validates against.
pub trait ValidationRules<I, K, V> {
    /// Why contents are invalid.
    type ContentsError;
    /// Whether the stack's item has a maximum damage value.
    fn has_max_damage(&self, stack: &ItemStackData<I, K, V>) -> bool;
    /// The component default is one, including on an empty stack.
    fn max_stack_size(&self, stack: &ItemStackData<I, K, V>) -> i32;
    /// Validate container sizes, then bundle sizes and weight, then charged
    /// projectile sizes. Only the immediate contained sizes are checked.
    fn validate_contents(&self, stack: &ItemStackData<I, K, V>) -> Result<(), Self::ContentsError>;
}
/// A created stack and any validation error.
pub type Creation<I, K, V, E> = (StackRef<I, K, V>, Option<ValidationError<E>>);
#[derive(Clone, Debug, PartialEq, Eq)]
/// Why a stack is invalid.
pub enum ValidationError<E> {
    /// It is both stackable and damageable.
    StackableDamageable,
    /// Its contents are invalid.
    Contents(E),
    /// It holds too many.
    TooManyItems {
        /// How many.
        count: i32,
        /// The most.
        maximum: i32,
    },
}
/// `ItemStack.validateComponents`: durability and stackability are exclusive.
pub fn durability_allows_stack_size(has_max_damage: bool, max_stack_size: i64) -> bool {
    !has_max_damage || max_stack_size <= 1
}

/// Checks durability, contents and count, in vanilla's order.
pub fn validate_strict<
    I: Copy + Eq,
    K: Clone + Eq,
    V: Clone + PartialEq,
    R: ValidationRules<I, K, V>,
>(
    stack: &ItemStackData<I, K, V>,
    rules: &R,
) -> Result<(), ValidationError<R::ContentsError>> {
    if !durability_allows_stack_size(
        rules.has_max_damage(stack),
        i64::from(rules.max_stack_size(stack)),
    ) {
        return Err(ValidationError::StackableDamageable);
    }
    rules
        .validate_contents(stack)
        .map_err(ValidationError::Contents)?;
    let count = stack.count();
    let maximum = rules.max_stack_size(stack);
    if count > maximum {
        return Err(ValidationError::TooManyItems { count, maximum });
    }
    Ok(())
}
/// A rejected patch restores the original raw patch, including redundant entries.
/// The error is returned for the caller's diagnostic logger.
/// Applies a patch, restoring it if validation fails.
pub fn apply_validated<
    I: Copy + Eq,
    K: Clone + Eq,
    V: Clone + PartialEq,
    R: ValidationRules<I, K, V>,
>(
    stack: &mut ItemStackData<I, K, V>,
    patch: &Patch<K, V>,
    rules: &R,
) -> Result<(), ValidationError<R::ContentsError>> {
    let previous = stack.components.as_patch();
    stack.components.apply_patch(patch);
    let result = validate_strict(stack, rules);
    if result.is_err() {
        stack.components.restore_patch(&previous);
    }
    result
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Why a template could not be made.
pub enum TemplateError {
    /// The item is air.
    EmptyItem,
    /// The stack holds nothing.
    EmptyStack,
}
impl fmt::Display for TemplateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::EmptyItem => "Item must be non-empty",
            Self::EmptyStack => "Stack must be non-empty",
        })
    }
}
impl std::error::Error for TemplateError {}
#[derive(Debug)]
struct Data<I, K, V> {
    item: I,
    air: I,
    count: i32,
    patch: Patch<K, V>,
}
#[derive(Debug)]
/// An immutable item template.
pub struct ItemTemplate<I, K, V>(Rc<Data<I, K, V>>);
impl<I, K, V> Clone for ItemTemplate<I, K, V> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<I: Copy + Eq, K: Clone + Eq, V: Clone + PartialEq> ItemTemplate<I, K, V> {
    /// The native constructor rejects zero, but permits negative counts.
    pub fn new(item: I, air: I, count: i32, patch: Patch<K, V>) -> Result<Self, TemplateError> {
        if item == air || count == 0 {
            return Err(TemplateError::EmptyItem);
        }
        Ok(Self(Rc::new(Data {
            item,
            air,
            count,
            patch,
        })))
    }
    /// From a stack, empty when it is air.
    pub fn from_stack(stack: &ItemStackData<I, K, V>, air: I) -> Result<Self, TemplateError> {
        Self::new(stack.item(), air, stack.count(), stack.visible_patch())
    }
    /// From a stack that must hold something.
    pub fn from_non_empty_stack(
        stack: &ItemStackData<I, K, V>,
        air: I,
    ) -> Result<Self, TemplateError> {
        if stack.is_empty() {
            return Err(TemplateError::EmptyStack);
        }
        Self::from_stack(stack, air)
    }
    /// The same with another count.
    pub fn from_non_empty_stack_with_count(
        stack: &ItemStackData<I, K, V>,
        air: I,
        count: i32,
    ) -> Result<Self, TemplateError> {
        if stack.is_empty() || count <= 0 {
            return Err(TemplateError::EmptyStack);
        }
        Self::new(stack.item(), air, count, stack.visible_patch())
    }
    /// Whether both share the same template.
    pub fn same_reference(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
    /// Its item.
    pub fn item(&self) -> I {
        self.0.item
    }
    /// Its count.
    pub fn count(&self) -> i32 {
        self.0.count
    }
    /// Its component patch.
    pub fn patch(&self) -> &Patch<K, V> {
        &self.0.patch
    }
    /// A template with another count.
    pub fn with_count(&self, count: i32) -> Result<Self, TemplateError> {
        if count == self.count() {
            return Ok(self.clone());
        }
        Self::new(self.item(), self.0.air, count, self.0.patch.clone())
    }
    /// The patched component for `key`, falling back to the prototype's.
    pub fn component<'a>(&'a self, prototype: &'a Prototype<K, V>, key: &K) -> Option<&'a V> {
        match self.0.patch.entries().iter().find(|(k, _)| k == key) {
            Some((_, value)) => value.as_ref(),
            None => prototype.get(key),
        }
    }
    /// Invalid creations return the store's canonical EMPTY. The optional error
    /// lets the caller log the rejected template without changing game behavior.
    pub fn create<R: ValidationRules<I, K, V>>(
        &self,
        stacks: &ItemStacks<I, K, V>,
        prototype: Prototype<K, V>,
        rules: &R,
    ) -> Creation<I, K, V, R::ContentsError> {
        self.apply(stacks, prototype, self.count(), &Patch::new([]), rules)
    }
    /// The supplied patch is the base; this template's patch takes precedence.
    pub fn apply<R: ValidationRules<I, K, V>>(
        &self,
        stacks: &ItemStacks<I, K, V>,
        prototype: Prototype<K, V>,
        count: i32,
        base: &Patch<K, V>,
        rules: &R,
    ) -> Creation<I, K, V, R::ContentsError> {
        let stack = stacks.create(self.item(), count, prototype);
        {
            let mut data = stack.write();
            data.components.apply_patch(base);
            data.components.apply_patch(self.patch());
        }
        let error = validate_strict(&stack.read(), rules).err();
        if error.is_some() {
            (stacks.empty(), error)
        } else {
            (stack, None)
        }
    }
}

impl<I: PartialEq, K: Eq, V: PartialEq> PartialEq for ItemTemplate<I, K, V> {
    fn eq(&self, other: &Self) -> bool {
        self.0.item == other.0.item
            && self.0.count == other.0.count
            && self.0.patch == other.0.patch
    }
}
