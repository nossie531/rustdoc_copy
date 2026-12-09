//! Provider of [`AsRefIterator`].

use std::cell::Ref;

/// A trait to convert self as reference iterator.
pub trait AsRefIterator {
    /// Iterator item type.
    type Item;

    /// Returns iterator.
    fn iter(&self) -> impl Iterator<Item = &Self::Item>;
}

impl<'a, T> AsRefIterator for Ref<'a, Vec<T>> {
    type Item = T;

    fn iter(&self) -> impl Iterator<Item = &T> {
        <[T]>::iter(self)
    }
}
