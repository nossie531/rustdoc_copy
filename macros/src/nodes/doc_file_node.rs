//! Provider of [`DocFileNode`].

use crate::doc_parts::*;
use crate::util::md_tools::*;
use crate::util::*;
use crate::*;
use proc_macro2::TokenStream;
use quote::ToTokens;
use uritemplate::UriTemplate;
use std::{env, fs};
use syn::parse::{Parse, ParseStream};
use syn::{Error, LitStr, Token};

/// Syntax node of [`doc_file`] macro.
pub struct DocFileNode {
    /// ID of document module.
    mod_id: syn::Ident,
    /// Markdown document path.
    md_path: syn::LitStr,
    /// Copy guard url.
    copy_guard: Option<syn::LitStr>,
}

impl DocFileNode {
    /// Translate input tokens to output tokens.
    pub fn translate(input: TokenStream) -> TokenStream {
        match syn_tools::parse::<Self>(input) {
            Ok(x) => x.into_token_stream(),
            Err(x) => x.into_token_stream(),
        }
    }
}

impl Parse for DocFileNode {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mod_id = input.parse()?;
        let _comma = input.parse::<Token![,]>()?;
        let md_path = input.parse::<syn::LitStr>()?;
        let copy_guard = input
            .peek(Token![,])
            .then(|| {
                let _comma = input.parse::<Token![,]>();
                input.parse::<syn::LitStr>()
            })
            .transpose()?;

        Ok(Self {
            mod_id,
            md_path,
            copy_guard,
        })
    }
}

impl ToTokens for DocFileNode {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        // Parse Markdown path.
        let md_path = self.md_path.value();
        let md_path = MdPath::from(md_path.as_str());

        // Read Markdown from file path.
        let md = &match fs::read_to_string(md_path.path()) {
            Ok(x) => x,
            Err(x) => {
                let err_pos = self.md_path.to_token_stream();
                let err_msg = Error::new_spanned(err_pos, x);
                tokens.extend(err_msg.into_compile_error());
                return;
            }
        };

        // Extract document chunk from fragment key.
        let root_chunk = &mut parse::parse_doc(md);
        let target_chunk = &match root_chunk.extract(md_path.key()) {
            Some(x) => x,
            None => {
                let err_pos = self.md_path.to_token_stream();
                let err_msg = Error::new_spanned(err_pos, msg::FRAGMENT_NOT_FOUND);
                tokens.extend(err_msg.into_compile_error());
                return;
            }
        };

        // Process copy guard.
        let copy_guard = self.copy_guard();
        if copy_guard.as_deref().is_some_and(|x| !root_chunk.has_url_under(x)) {
            tokens.extend(syn_tools::warn(msg::COPY_GUARD_NOT_WORKING));
        }

        // Write module tokens.
        let id = &self.mod_id;
        let doc_mod = &DocFileMod::new(id, target_chunk);
        tokens.extend(print::print_doc_file_mod(doc_mod, copy_guard.as_deref()));
    }
}

impl DocFileNode {
    fn copy_guard(&self) -> Option<String> {
        let pkg_ver = env::var("CARGO_PKG_VERSION").ok().unwrap();
        let copy_guard = &LitStr::value(self.copy_guard.as_ref()?);
        Some(UriTemplate::new(copy_guard).set("ver", pkg_ver).build())
    }
}
