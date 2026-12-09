//! Provider of [`LinkAdjuster`].

use crate::*;
use crate::util::md_tools::md_events::*;
use pulldown_cmark::{Event, LinkType};
use std::collections::VecDeque;

/// Markdown link adjuster.
pub struct LinkAdjuster<'a, I> {
    /// Events iterator.
    events: I,
    /// Copy guard URL root
    copy_guard: Option<String>,
    /// Buffered events.
    link_buf: VecDeque<Event<'a>>,
}

impl<'a, I> LinkAdjuster<'a, I>
where
    I: Iterator<Item = Event<'a>>,
{
    /// Creates a new instance.
    pub fn new(events: I) -> Self {
        Self {
            events,
            copy_guard: Default::default(),
            link_buf: Default::default(),
        }
    }

    /// Creates a new instance with the given copy guard.
    pub fn with_copy_guard(mut self, copy_guard: Option<String>) -> Self {
        self.copy_guard = copy_guard;
        self
    }
}

impl<'a, I> Iterator for LinkAdjuster<'a, I>
where
    I: Iterator<Item = Event<'a>>,
{
    type Item = Event<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        if !self.link_buf.is_empty() {
            return self.link_buf.pop_front();
        }

        let mut first_take = true;
        while let Some(event) = self.events.next() {
            if first_take && !event::is_link_start(&event) {
                return Some(event);
            }

            first_take = false;
            self.link_buf.push_back(event);
            if event::is_link_end(self.link_buf.back().unwrap()) {
                self.adjust_link();
                break;
            }
        }

        self.link_buf.pop_front()
    }
}

impl<'a, I> LinkAdjuster<'a, I> {
    /// Returns URL event.
    fn url_event(&self) -> Option<UrlEvent<'a>> {
        (!self.link_buf.is_empty()).then_some(())?;
        UrlEvent::try_from(self.link_buf[0].clone()).ok()
    }

    /// Returns sole label event.
    fn sole_label_event(&self) -> Option<LabelEvent<'a>> {
        const SIMPLE_LEN: usize = 3;
        (self.link_buf.len() == SIMPLE_LEN).then_some(())?;
        LabelEvent::try_from(self.link_buf[1].clone()).ok()
    }

    /// Returns `true` if given URL is guarded.
    fn is_guard_target(&self, url: &str) -> bool {
        self.copy_guard.as_ref().is_some_and(|x| url.starts_with(x))
    }

    /// Adjusts URL event.
    fn adjust_link(&mut self) {
        self.adjust_redundant_link();
        self.adjust_for_inlining();
        self.adjust_for_copy_guard();
    }

    /// Adjusts the current link for URL inlining.
    fn adjust_for_inlining(&mut self) {
        let url_event = self.url_event().unwrap();
        self.link_buf[0] = url_event.into_inlined().into();
    }

    /// Adjusts the current link for copy guard.
    fn adjust_for_copy_guard(&mut self) {
        let url_event = self.url_event().unwrap();
        if self.is_guard_target(&url_event.dest_url()) {
            self.link_buf[0] = url_event.into_unknown().into();
        }
    }

    /// Adjusts the current link with redundant reference.
    ///
    /// # Notes
    ///
    /// This function adjusts the links so that they do not trigger warnings from
    /// lint [`redundant_explicit_links`][lint]. Targets of the lint is a link
    /// such as ``[`some_api`][some_api]``. If such links are imported by
    /// attribute macro, the lint messages are a bit hard to understand.
    ///
    /// [lint]: https://doc.rust-lang.org/rustdoc/lints.html#redundant_explicit_links
    fn adjust_redundant_link(&mut self) {
        // Gets link events.
        let Some(url_event) = self.url_event() else {
            return;
        };
        let Some(label_event) = self.sole_label_event() else {
            return;
        };
        if !url_event.is_link() || url_event.link_type() != LinkType::Reference {
            return;
        }

        // Gets related values.
        let raw_id = &url_event.id();
        let id = util::trim_backtick(raw_id);
        let text = label_event.text();

        // Sets related values.
        if id == text {
            self.link_buf[0] = url_event
                .with_link_type(LinkType::Shortcut)
                .with_id("")
                .into();
        }
    }
}
