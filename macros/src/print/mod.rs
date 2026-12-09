//! Document printing system.

pub mod terms;
pub use link_adjuster::*;
pub use print_doc_chunk_mod::*;

mod link_adjuster;
mod print_doc_chunk_mod;

crate::cfg::from_md! {
    pub use print_doc_file_mod::*;
    mod print_doc_file_mod;
}

crate::cfg::from_rs! {
    pub use print_doc_share_mod::*;
    mod print_doc_share_mod;
}
