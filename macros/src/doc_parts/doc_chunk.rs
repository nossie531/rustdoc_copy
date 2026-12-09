//! Provider of [`DocChunk`].

use crate::util::md_tools::md_events::*;
use crate::util::md_tools::*;
use crate::util::*;
use pulldown_cmark::Event;
use std::cell::{Ref, RefCell, RefMut};
use std::collections::HashMap;
use std::rc::{Rc, Weak};

/// Markdown document chunk.
///
/// Document chunks are created from one of the following.
///
/// - Root of document
/// - Section of document
#[derive(Clone)]
pub struct DocChunk<'a>(Rc<RefCell<DocChunkCore<'a>>>);

/// Core of [`DocChunk`].
#[derive(Default)]
pub struct DocChunkCore<'a> {
    /// Heading level.
    level: u8,
    /// Rust ID.
    rs_id: Option<String>,
    /// Markdown Fragment ID.
    md_id: Option<String>,
    /// Meta information.
    meta: Rc<HashMap<String, String>>,
    /// Parent chunk.
    parent: Option<Weak<RefCell<DocChunkCore<'a>>>>,
    /// Events of head.
    head_events: Vec<Event<'a>>,
    /// Events of body.
    body_events: Vec<Event<'a>>,
    /// Child chunks.
    chunks: Vec<DocChunk<'a>>,
}

impl<'a> DocChunk<'a> {
    /// Creates a new empty root.
    pub(crate) fn new_empty_root(meta: HashMap<String, String>) -> Self {
        Self(Rc::new(RefCell::new(DocChunkCore {
            meta: Rc::new(meta),
            ..Default::default()
        })))
    }

    /// Creates a new empty chunk.
    pub(crate) fn new_empty_chunk(level: u8) -> Self {
        Self(Rc::new(RefCell::new(DocChunkCore {
            level,
            ..Default::default()
        })))
    }

    /// Returns `true` if this chunk is root.
    pub fn is_root(&self) -> bool {
        self.borrow().parent.is_none()
    }

    /// Returns the level
    pub fn level(&self) -> u8 {
        self.borrow().level
    }

    /// Returns title.
    pub fn title(&self) -> String {
        md_tools::text(self.borrow().head_events.iter().cloned())
    }

    /// Returns Rust ID.
    pub fn rs_id(&self) -> Option<String> {
        self.borrow().rs_id.clone()
    }

    /// Returns Markdown Fragment ID.
    pub fn md_id(&self) -> Option<String> {
        self.borrow().md_id.clone()
    }

    /// Returns events of heading.
    pub fn head_events(&self) -> impl AsRefIterator<Item = Event<'a>> + '_ {
        Ref::map(self.borrow(), |x| &x.head_events)
    }

    /// Returns events of body.
    pub fn body_events(&self) -> impl AsRefIterator<Item = Event<'a>> + '_ {
        Ref::map(self.borrow(), |x| &x.body_events)
    }

    /// Returns chunks.
    pub fn chunks(&self) -> impl AsRefIterator<Item = DocChunk<'a>> {
        Ref::map(self.borrow(), |x| &x.chunks)
    }

    /// Returns definitions blocks.
    pub fn defs(&self) -> impl AsKvRefIterator<Kv = (String, String)> {
        Ref::map(self.borrow(), |x| &*x.meta)
    }

    /// Returns borrowed body.
    pub fn borrow(&self) -> Ref<'_, DocChunkCore<'a>> {
        self.0.borrow()
    }

    /// Returns mutable borrowed body.
    pub fn borrow_mut(&self) -> RefMut<'_, DocChunkCore<'a>> {
        self.0.borrow_mut()
    }

    /// Returns parent chunk.
    pub fn parent(&self) -> Option<DocChunk<'a>> {
        self.borrow()
            .parent
            .as_ref()
            .map(|x| DocChunk(x.upgrade().unwrap()))
    }

    /// Returns `true` if some containing link is under the given URL.
    pub fn has_url_under(&self, url: &str) -> bool {
        for event in self.head_events().iter().chain(self.body_events().iter()) {
            let Ok(url_event) = UrlEvent::try_from(event.clone()) else { continue };
            if url_event.dest_url().starts_with(url) {
                return true;
            }
        }

        for chunk in self.chunks().iter() {
            if chunk.has_url_under(url) {
                return true;
            }
        }

        false
    }

    /// Sets Rust ID.
    pub fn set_rs_id(&mut self, value: String) {
        self.borrow_mut().rs_id = Some(value);
    }

    /// Sets Markdown Fragment ID.
    pub fn set_md_id(&mut self, value: String) {
        self.borrow_mut().md_id = Some(value);
    }

    /// Appends block.
    pub fn append_block(&mut self, block: Vec<Event<'a>>) {
        let this = &mut self.borrow_mut();
        if this.head_events.is_empty() {
            this.head_events = block;
        } else {
            this.body_events.extend(block);
        }
    }

    /// Appends child chunk.
    pub fn append_chunk(&mut self, child: DocChunk<'a>) -> Self {
        let this = &mut self.borrow_mut();
        let child_clone = child.clone();
        let child_edit = &mut child.borrow_mut();
        child_edit.meta = this.meta.clone();
        child_edit.parent = Some(Rc::downgrade(&self.0));
        this.chunks.push(child_clone);
        this.chunks.last().unwrap().clone()
    }

    /// Returns document chunk matched given key.
    pub fn extract(&mut self, key: Option<&str>) -> Option<Self> {
        let chunk = &mut find(self, key)?;
        adjust_root_heading(chunk, matches!(key, Some(MdPath::ANONYMOUS_ROOT)));
        adjust_tree_level(chunk, level_delta(chunk, key));
        return Some(chunk.clone());

        // Find chunk.
        fn find<'a>(chunk: &DocChunk<'a>, key: Option<&str>) -> Option<DocChunk<'a>> {
            if is_hit(chunk, key) {
                Some(chunk.clone())
            } else {
                chunk.chunks().iter().find_map(|x| find(x, key))
            }
        }

        // Returns `true` if key is hit at chunk.
        fn is_hit(chunk: &DocChunk, key: Option<&str>) -> bool {
            let Some(key) = key else { return true };
            let root_hit = chunk.level() == 1 && key == MdPath::ANONYMOUS_ROOT;
            let normal_hit = chunk.md_id().as_deref() == Some(key);
            root_hit || normal_hit
        }

        // Returns delta of heading levels.
        fn level_delta(chunk: &DocChunk, key: Option<&str>) -> i8 {
            match key {
                None => 0,
                Some(MdPath::ANONYMOUS_ROOT) => -1,
                _ => 1 - (chunk.level() as i8),
            }
        }

        // Adjust root heading.
        fn adjust_root_heading(chunk: &mut DocChunk, no_heading: bool) {
            if no_heading {
                chunk.borrow_mut().head_events.clear();
            }
        }

        // Adjust heading level in subtree.
        fn adjust_tree_level(chunk: &mut DocChunk, delta: i8) {
            adjust_chunk_level(chunk, delta);
            for mut chunk in chunk.borrow().chunks.iter().cloned() {
                adjust_tree_level(&mut chunk, delta);
            }
        }

        // Adjust heading level of document chunk.
        fn adjust_chunk_level(chunk: &mut DocChunk, delta: i8) {
            let chunk = &mut chunk.borrow_mut();
            let old_events = chunk.head_events.drain(..);
            let new_events = old_events.map(|x| md_tools::add_level(x, delta));
            let imports = new_events.collect::<Vec<_>>();
            chunk.head_events.extend(imports);
        }
    }
}
