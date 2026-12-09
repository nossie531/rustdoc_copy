//! Provider of [`proc_doc_share`].

use proc_macro as pm;
use crate::*;

cfg::doc_on! {
    use crate::nodes::*;
    use proc_macro2::TokenStream;
}

/// Process [`doc_share`].
pub fn proc_doc_share(attr: pm::TokenStream, body: pm::TokenStream) -> pm::TokenStream {
    cfg::doc_on!({
        let attr = TokenStream::from(attr);
        let body = TokenStream::from(body);
        let ret = DocShareNode::translate(attr, body);
        pm::TokenStream::from(ret)
    } else {
        _ = attr;
        body
    })
}
