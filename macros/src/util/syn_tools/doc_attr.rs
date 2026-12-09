//! `doc` attribute value reading tools.

/// Returns concatenated `doc` attribute values.
pub fn read_attrs(attrs: &[syn::Attribute]) -> String {
    attrs
        .iter()
        .filter_map(doc_val)
        .collect::<Vec<_>>()
        .join("\n")
}

/// Returns text of `doc` attribute.
///
/// # Notes
///
/// In following cases, only first case returns [`Some`] text.
///
/// - `#[doc = "This is doc comment"]`
/// - `#[doc("This is doc comment")]`
/// - `#[doc = "This is" + "doc comment"]`
/// - `#[doc = 42]`
/// - `#[not_doc = "This is doc comment."]`
///
/// (Others returns [`None`], because it is illegal format.)
pub fn doc_val(attr: &syn::Attribute) -> Option<String> {
    let syn::Meta::NameValue(ref nv) = attr.meta else {
        return None;
    };

    let syn::Expr::Lit(ref value) = nv.value else {
        return None;
    };

    let syn::Lit::Str(ref value) = value.lit else {
        return None;
    };

    nv.path.is_ident("doc").then(|| value.value())
}
