//! Item IDs.

use crate::util::syn_tools::*;

/// Name of head macros.
const HEAD: &str = "head";

/// Name of body macros.
const BODY: &str = "body";

/// Name of top macros.
const TOP: &str = "top";

/// Name of subs macros.
const SUBS: &str = "subs";

/// Name of definitions macros.
const DEFS: &str = "defs";

/// Name of all macros.
const ALL: &str = "all";

/// Name of base modules.
const BASE: &str = "base";

/// Name of side modules.
const SIDE: &str = "side";

/// Name of submodule.
const SUB: &str = "sub";

/// Returns ID of head macros.
pub fn head() -> syn::Ident {
    ns::id(HEAD)
}

/// Returns ID of body macros.
pub fn body() -> syn::Ident {
    ns::id(BODY)
}

/// Returns ID of top macros.
pub fn top() -> syn::Ident {
    ns::id(TOP)
}

/// Returns ID of subs macros.
pub fn subs() -> syn::Ident {
    ns::id(SUBS)
}

/// Returns ID of definitions macros.
pub fn defs() -> syn::Ident {
    ns::id(DEFS)
}

/// Returns ID of all macros.
pub fn all() -> syn::Ident {
    ns::id(ALL)
}

/// Returns ID of base modules.
pub fn base() -> syn::Ident {
    ns::id(BASE)
}

/// Returns ID of side modules.
pub fn side() -> syn::Ident {
    ns::id(SIDE)
}

/// Returns ID of sub modules.
pub fn sub() -> syn::Ident {
    ns::id(SUB)
}
