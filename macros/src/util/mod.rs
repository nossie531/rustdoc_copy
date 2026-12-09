//! Crate's utilities.

pub mod md_tools;
pub mod naming;
pub mod syn_tools;
pub use as_kv_ref_iterator::*;
pub use as_ref_iterator::*;
pub use fns::*;

mod as_kv_ref_iterator;
mod as_ref_iterator;
mod fns;
mod kv;
use kv::*;