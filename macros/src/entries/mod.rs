//! Procedural macro entry.

pub use proc_doc_on_only::*;

mod proc_doc_on_only;

crate::cfg::from_md! {
    pub use proc_doc_file::*;
    mod proc_doc_file;
}

crate::cfg::from_rs! {
    pub use proc_doc_share::*;
    mod proc_doc_share;
}
