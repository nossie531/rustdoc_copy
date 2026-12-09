//! Syntax tools.
//!
//! This module is working with the [`syn`] crate.

pub mod ns;
pub use fns::*;
mod fns;

crate::cfg::from_rs! {
    pub mod doc_attr;
    pub mod side_items;
    pub use base_item::*;
    pub use side_item::*;
    pub use skip_attr::*;
    mod base_item;
    mod side_item;
    mod skip_attr;
}
