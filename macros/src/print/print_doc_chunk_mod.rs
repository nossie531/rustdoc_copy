//! Provider of [`print_doc_chunk_mod()`].

use crate::doc_parts::*;
use crate::print::terms::*;
use crate::print::*;
use crate::util::md_tools::md_facade::*;
use crate::util::syn_tools::*;
use crate::util::*;
use proc_macro2::TokenStream;
use pulldown_cmark::Event;
use quote::quote;
use std::iter;

/// Returns tokens of given [`DocChunkMod`].
pub fn print_doc_chunk_mod(chunk_mod: &DocChunkMod, copy_guard: Option<&str>) -> TokenStream {
    let head_macro = self::print_head_macro(chunk_mod, copy_guard);
    let body_macro = self::print_body_macro(chunk_mod, copy_guard);
    let defs_macro = self::print_defs_macro(chunk_mod, copy_guard);
    let top_macro = self::print_top_macro(chunk_mod);
    let subs_macro = self::print_subs_macro(chunk_mod);
    let all_macro = self::print_all_macro(chunk_mod);
    let sub_mod = self::sub_mod(chunk_mod, copy_guard);
    let contents = quote! {
        #head_macro
        #body_macro
        #defs_macro
        #top_macro
        #subs_macro
        #all_macro
        #sub_mod
    };

    templates::module(chunk_mod.mod_id(), &contents)
}

/// Returns `head!` macro tokens.
fn print_head_macro(chunk_mod: &DocChunkMod, copy_guard: Option<&str>) -> TokenStream {
    let events = chunk_mod.chunk().head_events();
    let events = self::adjust_links(events.iter().cloned(), copy_guard);
    let md = MdPrinter::print_without_defs(events);
    let tokens = &syn_tools::text(&md);
    templates::doc_macro(&ids::head(), tokens)
}

/// Returns `body!` macro tokens.
fn print_body_macro(chunk_mod: &DocChunkMod, copy_guard: Option<&str>) -> TokenStream {
    let events = chunk_mod.chunk().body_events();
    let events = self::adjust_links(events.iter().cloned(), copy_guard);
    let md = MdPrinter::print_without_defs(events);
    let tokens = &syn_tools::text(&md);
    templates::doc_macro(&ids::body(), tokens)
}

/// Returns `defs!` macro tokens.
fn print_defs_macro(chunk_mod: &DocChunkMod, copy_guard: Option<&str>) -> TokenStream {
    if !chunk_mod.is_root() {
        return quote! {};
    }

    let chunk = chunk_mod.chunk();
    let md = chunk
        .defs()
        .iter()
        .filter(move |(_, url)| !copy_guard.is_some_and(|x| url.starts_with(x)))
        .map(|(key, url)| format!("[{key}]: {url}"))
        .collect::<Vec<_>>().join("\n");
    let tokens = &syn_tools::text(&md);
    templates::doc_macro(&ids::defs(), tokens)
}

/// Returns `subs!` macro tokens.
fn print_subs_macro(chunk_mod: &DocChunkMod) -> TokenStream {
    let path = chunk_mod.mod_path();
    let chunks = chunk_mod.chunk().chunks();
    let chunks = chunks.iter();
    let sub_ids = chunks.filter_map(|x| x.rs_id().as_deref().map(ns::id));
    let sub_macros = sub_ids.map(|x| paths::sub_all_macro(&x));
    let sub_macros_calls = sub_macros.map(|x| quote! { #path::#x!() });
    let concat = &templates::concat(sub_macros_calls);
    templates::doc_macro(&ids::subs(), concat)
}

/// Returns `top!` macro tokens.
fn print_top_macro(chunk_mod: &DocChunkMod) -> TokenStream {
    let path = chunk_mod.mod_path();
    let all_macros = [paths::head_macro(), paths::body_macro()].into_iter();
    let all_macros_call = all_macros.map(|x| quote! { #path::#x!() });
    let concat = &templates::concat(all_macros_call);
    templates::doc_macro(&ids::top(), concat)
}

/// Returns `all!` macro tokens.
fn print_all_macro(chunk_mod: &DocChunkMod) -> TokenStream {
    let path = chunk_mod.mod_path();
    let top_macros = iter::once(paths::top_macro());
    let subs_macros = iter::once(paths::subs_macro());
    let defs_macros = chunk_mod.is_root().then_some(paths::defs_macro());
    let all_macros = top_macros.chain(subs_macros).chain(defs_macros);
    let all_macros_calls = all_macros.map(|x| quote! { #path::#x!() });
    let concat = &templates::concat(all_macros_calls);
    templates::doc_macro(&ids::all(), concat)
}

/// Returns `sub` module tokens.
fn sub_mod(chunk_mod: &DocChunkMod, copy_guard: Option<&str>) -> TokenStream {
    let path = &ns::path_with(chunk_mod.mod_path(), [&ids::sub()]);
    let chunks = chunk_mod.chunk().chunks();
    let sub_items = chunks.iter().map(|x| self::sub_item_mod(path, x, copy_guard));
    let sub_items_tokens = &quote! { #(#sub_items)* };
    templates::module(&ids::sub(), sub_items_tokens)
}

/// Returns `sub` item module tokens.
fn sub_item_mod(path: &syn::Path, chunk: &DocChunk, copy_guard: Option<&str>) -> TokenStream {
    assert!(!chunk.is_root() && chunk.rs_id().is_some());
    let id = &ns::id(&chunk.rs_id().unwrap());
    let path = &ns::path_with(path, [id]);
    let chunk_mod = DocChunkMod::new_sub(path, chunk);
    self::print_doc_chunk_mod(&chunk_mod, copy_guard)
}

/// Adjust links.
fn adjust_links<'a>(
    events: impl Iterator<Item = Event<'a>>,
    copy_guard: Option<&str>,
) -> impl Iterator<Item = Event<'a>> {
    LinkAdjuster::new(events).with_copy_guard(copy_guard.map(str::to_string))
}
