//! Crate's prelude.

pub use crate::doc_on_only;

#[cfg(feature = "from_md")]
pub use crate::doc_file;

#[cfg(feature = "from_rs")]
pub use crate::doc_share;
