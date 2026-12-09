//! Utility functions for syntax.

use proc_macro2::TokenStream;
use syn::parse::Parse;

/// Returns parsed syntax.
pub fn parse<T>(input: TokenStream) -> Result<T, TokenStream>
where
    T: Parse,
{
    syn::parse2(input).map_err(syn::Error::into_compile_error)
}

/// Returns token stream of text.
pub fn text(value: &str) -> TokenStream {
    quote::quote! { #value }
}

/// Returns token stream that output a compiler warning.
/// 
/// # Notes
/// 
/// This function is lesser polyfill for nightly only feature
/// [`proc_macro_diagnostic`][pmd].
/// 
/// Unfortunately, this function outputs warning messages
/// that contain extraneous information such as "_DUMMY".
/// 
/// [pmd]: https://github.com/rust-lang/rust/issues/54140
pub fn warn(msg: &str) -> TokenStream {
    quote::quote! {
        const _: usize = {
            #[deprecated = #msg]
            const _DUMMY: usize = 0;
            _DUMMY
        };
    }
}
