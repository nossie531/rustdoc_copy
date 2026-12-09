//! Provider of [`DocFileMod`].

use crate::doc_parts::*;

/// Module parts for [`doc_file`][crate::doc_file].
pub struct DocFileMod<'a, 'd> {
    /// ID of document module.
    mod_id: &'a syn::Ident,
    /// Document chunk.
    chunk: &'a DocChunk<'d>,
}

impl<'a, 'd> DocFileMod<'a, 'd> {
    /// Creates a new instance.
    pub fn new(mod_id: &'a syn::Ident, chunk: &'a DocChunk<'d>) -> Self {
        Self { mod_id, chunk }
    }

    /// Returns ID of document module.
    pub fn mod_id(&self) -> &'a syn::Ident {
        self.mod_id
    }

    /// Returns document chunk.
    pub fn chunk(&self) -> &'a DocChunk<'d> {
        self.chunk
    }
}
