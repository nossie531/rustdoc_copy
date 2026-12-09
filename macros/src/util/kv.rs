//! Provider of [`Kv`].

/// Key-value trait.
pub trait Kv {
    /// Key.
    type Key;

    /// Value.
    type Value;
}

impl<K, V> Kv for (K, V) {
    type Key = K;

    type Value = V;
}
