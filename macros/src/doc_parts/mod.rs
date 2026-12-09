//! Document parts.

pub mod chunk_id;
pub use doc_chunk::*;
pub use doc_chunk_mod::*;

mod doc_chunk;
mod doc_chunk_mod;

crate::cfg::from_md! {
    pub use doc_file_mod::*;
    mod doc_file_mod;
}

crate::cfg::from_rs! {
    pub use doc_share_mod::*;
    mod doc_share_mod;
}
