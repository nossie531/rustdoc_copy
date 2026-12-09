//! Provider of [`proc_doc_file`].

use proc_macro as pm;
use crate::*;

cfg::doc_on! {
    use crate::nodes::*;
    use proc_macro2::TokenStream;
}

/// Process [`doc_file`].
pub fn proc_doc_file(input: pm::TokenStream) -> pm::TokenStream {
    cfg::doc_on!({
        let input = TokenStream::from(input);
        let ret = DocFileNode::translate(input);
        pm::TokenStream::from(ret)
    } else {
        _ = input;
        pm::TokenStream::new()
    })
}
