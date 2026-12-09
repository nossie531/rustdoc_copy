//! Rustdoc comment copy helper.
//!
//! _The author of this crate is not good at English._  
//! _Forgive me if the document is hard to read._
//!
//! <!-- `README.md` parts begin -->
#![cfg_attr(
    all(feature = "doc_on", feature = "from_rs", feature = "from_md"), 
    doc = concat!(
        doc::sub::core_items::all!(),
        doc::sub::features::all!(),
        doc::sub::examples::all!(),
        doc::sub::tips::all!(),
        doc::sub::troubleshooting::all!()
    ))]
//! <!-- `README.md` parts end -->

#![warn(missing_docs)]
#![cfg_attr(not(test), no_std)]

// Imports documents.
#[cfg(feature = "from_md")]
doc_file!(doc, "README.md#", "https://docs.rs/rustdoc_copy/{ver}/");

// Public items.
pub mod docs;
pub mod prelude;
pub use rustdoc_copy_macro;
pub use rustdoc_copy_macro::doc_on_only;

// Limited items.
#[cfg(feature = "from_rs")]
pub use rustdoc_copy_macro::doc_share;

// Internal items.
#[cfg(feature = "from_md")]
mod doc_file;

// Compile error tests.
#[doc(hidden)]
#[cfg(feature = "doc_on")]
#[path = "../tests_compile_fail/mod.rs"]
mod tests_compile_fail;
