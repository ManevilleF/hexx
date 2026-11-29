//! Optimized storage module inspired by [this article]
//!
//! According to our benchmarks:
//!
//! * [`HexagonalMap`] is up to ~15x faster than a hash map
//! * [`RombusMap`] is up to ~100x faster than a hash map
//!
//! # Maximum map sizes
//!
//! Dense storages allocate one element per coordinate:
//! * [`RombusMap`] holds `rows * columns` elements
//! * [`RectMap`] holds `dim.x * dim.y` elements
//! * [`HexagonalMap`] and [`HexModMap`] hold
//!   [`Hex::range_count(radius)`](crate::Hex::range_count) elements
//!
//! These element counts must fit in a `u32`: [`RombusMap`] and [`RectMap`]
//! panic with an explicit message instead of silently wrapping.
//!
//! [this article]: https://www.redblobgames.com/grids/hexagons/#map-storage
pub(crate) mod hexagonal;
pub(crate) mod hexmod;
pub(crate) mod rect;
pub(crate) mod rombus;

pub use hexagonal::HexagonalMap;
pub use hexmod::HexModMap;
pub use rect::{RectMap, RectMetadata, WrapStrategy};
pub use rombus::RombusMap;

macro_rules! storage_impl {
    ($ty:ty) => {
        impl<T> std::ops::Index<crate::Hex> for $ty {
            type Output = T;

            fn index(&self, index: crate::Hex) -> &Self::Output {
                self.get(index).unwrap()
            }
        }

        impl<T> std::ops::Index<&crate::Hex> for $ty {
            type Output = T;

            fn index(&self, index: &crate::Hex) -> &Self::Output {
                self.get(*index).unwrap()
            }
        }

        impl<T> std::ops::IndexMut<crate::Hex> for $ty {
            fn index_mut(&mut self, index: crate::Hex) -> &mut Self::Output {
                self.get_mut(index).unwrap()
            }
        }

        impl<T> std::ops::IndexMut<&crate::Hex> for $ty {
            fn index_mut(&mut self, index: &crate::Hex) -> &mut Self::Output {
                self.get_mut(*index).unwrap()
            }
        }
    };
}

storage_impl!(HexagonalMap<T>);
storage_impl!(RombusMap<T>);
storage_impl!(HexModMap<T>);
storage_impl!(RectMap<T>);

/// Trait grouping common features for hexagonal storage types.
///
/// Implemented for
/// - [`HexagonalMap<T>`](HexagonalMap)
/// - [`RombusMap<T>`](RombusMap)
/// - [`HexModMap<T>`](HexModMap)
/// - [`RectMap<T>`](RectMap)
#[cfg_attr(
    not(feature = "bevy_platform"),
    doc = "- [`HashMap<Hex, T>`](std::collections::HashMap)"
)]
#[cfg_attr(
    feature = "bevy_platform",
    doc = "- [`HashMap<Hex, T>`](bevy_platform::collections::HashMap)"
)]
pub trait HexStore<T> {
    /// Returns a reference the stored value associated with `idx`.
    /// Returns `None` if `idx` is out of bounds
    #[must_use]
    fn get(&self, hex: crate::Hex) -> Option<&T>;

    /// Returns a mutable reference the stored value associated with `idx`.
    /// Returns `None` if `idx` is out of bounds
    #[must_use]
    fn get_mut(&mut self, hex: crate::Hex) -> Option<&mut T>;

    /// An iterator visiting all values in arbitrary order.
    /// The iterator element type is `&'s T`.
    fn values<'s>(&'s self) -> impl ExactSizeIterator<Item = &'s T>
    where
        T: 's;

    /// An iterator visiting all values mutably in arbitrary order.
    /// The iterator element type is `&'s mut T`.
    fn values_mut<'s>(&'s mut self) -> impl ExactSizeIterator<Item = &'s mut T>
    where
        T: 's;

    /// An iterator visiting all key-value pairs in arbitrary order.
    /// The iterator element type is `(Hex, &'s T)`.
    fn iter<'s>(&'s self) -> impl ExactSizeIterator<Item = (crate::Hex, &'s T)>
    where
        T: 's;

    /// An iterator visiting all key-value pairs in arbitrary order with mutable
    /// references to the values.
    /// The iterator element type is `(Hex, &'s mut T)`.
    fn iter_mut<'s>(&'s mut self) -> impl ExactSizeIterator<Item = (crate::Hex, &'s mut T)>
    where
        T: 's;

    /// Returns `true` if the storage contains a value associated with `hex`.
    #[inline]
    #[must_use]
    fn contains(&self, hex: crate::Hex) -> bool {
        self.get(hex).is_some()
    }

    /// Replaces the stored value associated with `hex` with `value`, returning
    /// the old value. Does nothing and returns `None` if `hex` is out of bounds
    #[inline]
    fn replace(&mut self, hex: crate::Hex, value: T) -> Option<T> {
        self.get_mut(hex).map(|slot| std::mem::replace(slot, value))
    }
}

impl<T, S: std::hash::BuildHasher> HexStore<T> for std::collections::HashMap<crate::Hex, T, S> {
    #[inline]
    fn get(&self, hex: crate::Hex) -> Option<&T> {
        self.get(&hex)
    }

    #[inline]
    fn get_mut(&mut self, hex: crate::Hex) -> Option<&mut T> {
        self.get_mut(&hex)
    }

    #[inline]
    fn values<'s>(&'s self) -> impl ExactSizeIterator<Item = &'s T>
    where
        T: 's,
    {
        self.values()
    }

    #[inline]
    fn values_mut<'s>(&'s mut self) -> impl ExactSizeIterator<Item = &'s mut T>
    where
        T: 's,
    {
        self.values_mut()
    }

    #[inline]
    fn iter<'s>(&'s self) -> impl ExactSizeIterator<Item = (crate::Hex, &'s T)>
    where
        T: 's,
    {
        self.iter().map(|(k, v)| (*k, v))
    }

    #[inline]
    fn iter_mut<'s>(&'s mut self) -> impl ExactSizeIterator<Item = (crate::Hex, &'s mut T)>
    where
        T: 's,
    {
        self.iter_mut().map(|(k, v)| (*k, v))
    }
}

#[cfg(feature = "bevy_platform")]
impl<T, S: core::hash::BuildHasher> HexStore<T>
    for bevy_platform::collections::HashMap<crate::Hex, T, S>
{
    #[inline]
    fn get(&self, hex: crate::Hex) -> Option<&T> {
        self.get(&hex)
    }

    #[inline]
    fn get_mut(&mut self, hex: crate::Hex) -> Option<&mut T> {
        self.get_mut(&hex)
    }

    #[inline]
    fn values<'s>(&'s self) -> impl ExactSizeIterator<Item = &'s T>
    where
        T: 's,
    {
        self.values()
    }

    #[inline]
    fn values_mut<'s>(&'s mut self) -> impl ExactSizeIterator<Item = &'s mut T>
    where
        T: 's,
    {
        self.values_mut()
    }

    #[inline]
    fn iter<'s>(&'s self) -> impl ExactSizeIterator<Item = (crate::Hex, &'s T)>
    where
        T: 's,
    {
        self.iter().map(|(k, v)| (*k, v))
    }

    #[inline]
    fn iter_mut<'s>(&'s mut self) -> impl ExactSizeIterator<Item = (crate::Hex, &'s mut T)>
    where
        T: 's,
    {
        self.iter_mut().map(|(k, v)| (*k, v))
    }
}
