//! Procedural macro nodes.

crate::cfg::from_md! {
    pub use doc_file_node::*;
    mod doc_file_node;
}

crate::cfg::from_rs! {
    pub use doc_share_node::*;
    mod doc_share_node;
}
