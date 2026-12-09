//! Markdown tools.
//!
//! This module is working with the [`pulldown_cmark`] and
//! [`pulldown_cmark_to_cmark`] crate.

pub mod md_events;
pub mod md_facade;
pub use fns::*;
pub use md_outline::*;
pub use md_path::*;

mod fns;
mod md_outline;
mod md_path;
