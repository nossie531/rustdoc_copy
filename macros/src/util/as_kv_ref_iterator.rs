//! Provider of [`AsKvRefIterator`].

use std::cell::Ref;
use std::collections::HashMap;
use crate::util::*;

/// A trait to convert self as key-value reference iterator.
pub trait AsKvRefIterator {
    /// Iterator item type.
    type Kv: Kv;

    /// Returns iterator.
    fn iter(&self) -> impl Iterator<Item = (&<Self::Kv as Kv>::Key, &<Self::Kv as Kv>::Value)>;
}

impl<'a, K, V> AsKvRefIterator for Ref<'a, HashMap<K, V>> {
    type Kv = (K, V);

    fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        HashMap::iter(self)
    }
}
