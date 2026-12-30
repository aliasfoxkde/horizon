//! Synchronized typed values with native callback/dirty ordering.
//! Serializer codecs and complete entity schemas are separate.
use crate::compression::invalid;
use std::{fmt, io};
#[derive(Clone, Copy, Debug)]
/// One synchronized field's value.
pub struct DataValue<T> {
    /// Its field id.
    pub id: u8,
    /// Its value.
    pub value: T,
}
#[derive(Clone, Copy, Debug)]
struct Entry<T> {
    id: u8,
    initial: T,
    value: T,
    dirty: bool,
}
#[derive(Clone, Debug)]
/// A set of synchronized typed fields.
pub struct SyncedValues<T> {
    entries: Vec<Entry<T>>,
    dirty: bool,
}
#[derive(Debug)]
/// Why a synchronized update failed.
pub enum DataError<E> {
    /// The field id is unknown.
    UnknownId(u8),
    /// The observer failed.
    Observer(E),
}
impl<E: fmt::Display> fmt::Display for DataError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownId(id) => write!(f, "unknown synchronized field ID {id}"),
            Self::Observer(e) => e.fmt(f),
        }
    }
}
impl<E: std::error::Error + 'static> std::error::Error for DataError<E> {}
/// Told when synchronized fields change.
pub trait Observer<T: SyncedValue = f32> {
    /// Its error.
    type Error;
    /// After one field changed, before it is marked dirty.
    fn updated(&mut self, data: &mut SyncedValues<T>, id: u8) -> Result<(), Self::Error>;
    /// After a batch was assigned.
    fn assigned(
        &mut self,
        _data: &mut SyncedValues<T>,
        _values: &[DataValue<T>],
    ) -> Result<(), Self::Error> {
        Ok(())
    }
}
/// Equality used by the corresponding boxed native serializer value.
/// Equality matching vanilla's boxed serializer values.
pub trait SyncedValue: Clone {
    /// Whether two values are equal as vanilla compares them.
    fn native_equal(&self, other: &Self) -> bool;
}
impl SyncedValue for f32 {
    fn native_equal(&self, other: &Self) -> bool {
        self.to_bits() == other.to_bits() || (self.is_nan() && other.is_nan())
    }
}
impl SyncedValue for u8 {
    fn native_equal(&self, other: &Self) -> bool {
        self == other
    }
}
impl SyncedValue for bool {
    fn native_equal(&self, other: &Self) -> bool {
        self == other
    }
}
impl<T: SyncedValue> SyncedValues<T> {
    /// From field values; ids must be unique and below 255.
    pub fn new(values: &[DataValue<T>]) -> io::Result<Self> {
        let mut entries = values
            .iter()
            .map(|v| Entry {
                id: v.id,
                initial: v.value.clone(),
                value: v.value.clone(),
                dirty: false,
            })
            .collect::<Vec<_>>();
        entries.sort_unstable_by_key(|e| e.id);
        if entries.iter().any(|e| e.id == 255) || entries.windows(2).any(|e| e[0].id == e[1].id) {
            return Err(invalid("duplicate or reserved synchronized field ID"));
        }
        Ok(Self {
            entries,
            dirty: false,
        })
    }
    fn index(&self, id: u8) -> Result<usize, u8> {
        self.entries
            .binary_search_by_key(&id, |e| e.id)
            .map_err(|_| id)
    }
    /// A field's value, or its id when unknown.
    pub fn get(&self, id: u8) -> Result<T, u8> {
        Ok(self.entries[self.index(id)?].value.clone())
    }
    /// Whether anything changed since it was taken.
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }
    /// Whether one field changed.
    pub fn item_dirty(&self, id: u8) -> Result<bool, u8> {
        Ok(self.entries[self.index(id)?].dirty)
    }
    /// Whether a field still has its initial value.
    pub fn is_default(&self, id: u8) -> Result<bool, u8> {
        let e = &self.entries[self.index(id)?];
        Ok(e.initial.native_equal(&e.value))
    }
    /// Sets one field, telling the observer before marking it dirty.
    pub fn set<O: Observer<T>>(
        &mut self,
        id: u8,
        value: T,
        force: bool,
        observer: &mut O,
    ) -> Result<(), DataError<O::Error>> {
        let index = self.index(id).map_err(DataError::UnknownId)?;
        if force || !value.native_equal(&self.entries[index].value) {
            self.entries[index].value = value;
            observer.updated(self, id).map_err(DataError::Observer)?;
            self.entries[index].dirty = true;
            self.dirty = true;
        }
        Ok(())
    }
    /// Received values always notify, even when equal, and do not set/clear dirty
    /// flags. A failure preserves earlier entries and skips later/batch callbacks.
    /// Assigns received values, always notifying.
    pub fn assign<O: Observer<T>>(
        &mut self,
        values: &[DataValue<T>],
        observer: &mut O,
    ) -> Result<(), DataError<O::Error>> {
        for v in values {
            let index = self.index(v.id).map_err(DataError::UnknownId)?;
            self.entries[index].value = v.value.clone();
            observer.updated(self, v.id).map_err(DataError::Observer)?;
        }
        observer.assigned(self, values).map_err(DataError::Observer)
    }
    /// Takes the changed fields, clearing both dirty levels.
    pub fn take_dirty(&mut self) -> Option<Vec<DataValue<T>>> {
        if !self.dirty {
            return None;
        }
        self.dirty = false;
        let mut values = Vec::new();
        for e in &mut self.entries {
            if e.dirty {
                e.dirty = false;
                values.push(DataValue {
                    id: e.id,
                    value: e.value.clone(),
                });
            }
        }
        Some(values)
    }
    /// The fields that differ from their initials, if any.
    pub fn non_default(&self) -> Option<Vec<DataValue<T>>> {
        let values: Vec<_> = self
            .entries
            .iter()
            .filter(|e| !e.initial.native_equal(&e.value))
            .map(|e| DataValue {
                id: e.id,
                value: e.value.clone(),
            })
            .collect();
        if values.is_empty() {
            None
        } else {
            Some(values)
        }
    }
}
