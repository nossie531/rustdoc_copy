//! Side items.
//!
//! This module provides new types for each syntax type, implementing
//! [`SideItem`](super::SideItem).

pub use field_nt::*;
pub use impl_item_nt::*;
pub use trait_item_nt::*;
pub use variant_nt::*;

mod field_nt;
mod impl_item_nt;
mod trait_item_nt;
mod variant_nt;
