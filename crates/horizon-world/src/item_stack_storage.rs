//! Item-stack data kernels over component storage. Stable object identity belongs
//! to the containing item store; CopyResult::Empty means its canonical EMPTY.
use crate::component_patch::{ComponentMap, Patch, Prototype};
#[derive(Clone, Debug)]
/// A stack's data over component storage.
pub struct ItemStackData<I, K, V> {
    item: I,
    air: I,
    /// How many are in it.
    pub count: i32,
    /// Its pop animation time.
    pub pop_time: i32,
    /// Its components.
    pub components: ComponentMap<K, V>,
}
#[derive(Clone, Debug)]
/// The result of copying: nothing, or a stack.
pub enum CopyResult<T> {
    /// The canonical empty stack.
    Empty,
    /// A copy.
    Stack(
        /// The copy.
        T,
    ),
}
impl<I: Copy + Eq, K: Clone + Eq, V: Clone + PartialEq> ItemStackData<I, K, V> {
    /// A stack of an item.
    pub fn new(item: I, air: I, count: i32, prototype: Prototype<K, V>) -> Self {
        Self {
            item,
            air,
            count,
            pop_time: 0,
            components: ComponentMap::new(prototype),
        }
    }
    /// Whether it holds nothing.
    pub fn is_empty(&self) -> bool {
        self.item == self.air || self.count <= 0
    }
    /// The item stored, even when empty.
    pub fn stored_item(&self) -> I {
        self.item
    }
    /// The item, air when empty.
    pub fn item(&self) -> I {
        if self.is_empty() { self.air } else { self.item }
    }
    /// How many, zero when empty.
    pub fn count(&self) -> i32 {
        if self.is_empty() { 0 } else { self.count }
    }
    /// One component, none when empty.
    pub fn component(&self, key: &K) -> Option<&V> {
        if self.is_empty() {
            None
        } else {
            self.components.get(key)
        }
    }
    /// Its components as a patch, empty when empty.
    pub fn visible_patch(&self) -> Patch<K, V> {
        if self.is_empty() {
            Patch::new([])
        } else {
            self.components.as_patch()
        }
    }
    /// A copy, or empty when empty.
    pub fn copy(&self) -> CopyResult<Self> {
        if self.is_empty() {
            CopyResult::Empty
        } else {
            CopyResult::Stack(self.clone())
        }
    }
    /// A copy with another count.
    pub fn copy_with_count(&self, count: i32) -> CopyResult<Self> {
        match self.copy() {
            CopyResult::Empty => CopyResult::Empty,
            CopyResult::Stack(mut s) => {
                s.count = count;
                CopyResult::Stack(s)
            }
        }
    }
    /// A copy, then emptied.
    pub fn copy_and_clear(&mut self) -> CopyResult<Self> {
        if self.is_empty() {
            return CopyResult::Empty;
        }
        let copy = self.copy();
        self.count = 0;
        copy
    }
    /// Adds to the count.
    pub fn grow(&mut self, amount: i32) {
        self.count = self.count().wrapping_add(amount);
    }
    /// Takes from it.
    pub fn shrink(&mut self, amount: i32) {
        self.grow(amount.wrapping_neg());
    }
    /// Caps it.
    pub fn limit_size(&mut self, limit: i32) {
        if !self.is_empty() && self.count() > limit {
            self.count = limit;
        }
    }
    /// Splits an amount off, returning it.
    pub fn split(&mut self, amount: i32) -> CopyResult<Self> {
        let amount = amount.min(self.count());
        let copy = self.copy_with_count(amount);
        self.shrink(amount);
        copy
    }
    /// A copy as another item with a prototype and count.
    pub fn transmute_copy(
        &self,
        item: I,
        prototype: Prototype<K, V>,
        count: i32,
    ) -> CopyResult<Self> {
        if self.is_empty() {
            return CopyResult::Empty;
        }
        CopyResult::Stack(Self {
            item,
            air: self.air,
            count,
            pop_time: 0,
            components: ComponentMap::from_patch(prototype, &self.components.as_patch()),
        })
    }
    /// Whether both hold the same item.
    pub fn same_item(&self, other: &Self) -> bool {
        self.item() == other.item()
    }
    /// Whether both hold it with equal components.
    pub fn same_item_components(&self, other: &Self) -> bool {
        self.same_item(other)
            && ((self.is_empty() && other.is_empty()) || self.components == other.components)
    }
    /// Whether both hold the same thing in the same count.
    pub fn matches(&self, other: &Self) -> bool {
        self.count() == other.count() && self.same_item_components(other)
    }
    /// Consumes an amount, unless materials are infinite.
    pub fn consume<E>(
        &mut self,
        amount: i32,
        has_actor: bool,
        infinite: impl FnOnce(&mut Self) -> Result<bool, E>,
    ) -> Result<(), E> {
        if !has_actor || !infinite(self)? {
            self.shrink(amount);
        }
        Ok(())
    }
    /// The same, returning what was consumed.
    pub fn consume_and_return<E>(
        &mut self,
        amount: i32,
        has_actor: bool,
        infinite: impl FnOnce(&mut Self) -> Result<bool, E>,
    ) -> Result<CopyResult<Self>, E> {
        let copy = self.copy_with_count(amount);
        self.consume(amount, has_actor, infinite)?;
        Ok(copy)
    }
}
