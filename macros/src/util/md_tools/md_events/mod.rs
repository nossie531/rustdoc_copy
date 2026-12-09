//! Markdown events.

pub mod event;
pub use label_event::*;
pub use url_event::*;

mod label_event;
mod url_event;
