//! Provider of [`MdPrinter`].

use crate::*;
use pulldown_cmark::{CowStr, Event, LinkType, Tag};
use pulldown_cmark_to_cmark as cm2cm;
use pulldown_cmark_to_cmark::Error;
use crate::util::md_tools::md_facade::*;

/// Markdown printer.
pub(crate) struct MdPrinter {}

impl MdPrinter {
    /// Prints Markdown.
    pub fn print<'a>(events: impl Iterator<Item = Event<'a>>) -> String {
        let mut md = String::new();
        let result = cm2cm::cmark(events, &mut md, MdParser::options());
        match result {
            Ok(_) => return md,
            Err(Error::FormatFailed(_)) => unreachable!("{}", msg::FORMAT_SHOULD_SUCCESS),
            Err(_) => panic!("{}", msg::MD_PRINT_FAIL),
        }
    }

    /// Prints Markdown without reference definition part.
    ///
    /// # Implementation notes
    ///
    /// This function is about 2 times slower than ideal.
    ///
    /// This is a workaround for the following behaviors.
    ///
    /// - In [`pulldown_cmark`], Rustdoc API style links are treated as broken links.
    /// - Broken links are imported as undefined link by [`MyBrokenLinkSolver`].
    /// - In [`pulldown_cmark_to_cmark`], undefined links are formatted as inline references.
    /// - As a result, undefined links cannot be displayed in their original format.
    ///
    /// To resolve this, we take the following slow approach.
    ///
    /// 1. Convert undefined links to reference format, and use only the body part.
    /// 2. The split point of the body and definition parts is determined by re-analyzing.
    pub fn print_without_defs<'a>(events: impl Iterator<Item = Event<'a>>) -> String {
        let md = Self::print(events.map(Self::repair));
        let body_len = Self::body_len(&md);
        md[..body_len].to_string()
    }

    /// Returns body length of the given Markdown text.
    fn body_len(md: &str) -> usize {
        let reparsed_events = MdParser::parse(&md).events;
        let ref_defs = reparsed_events.reference_definitions();
        ref_defs.iter().map(|x| x.1.span.start).min().unwrap_or(md.len())
    }

    /// Repair event with undefined link.
    fn repair(event: Event) -> Event {
        let Event::Start(tag) = &event else {
            return event;
        };

        let Tag::Link { id, title, link_type, .. } = &tag else {
            return event;
        };

        let Some(repaired_link_type) = (match link_type {
            LinkType::ReferenceUnknown => Some(LinkType::Reference),
            LinkType::CollapsedUnknown => Some(LinkType::Collapsed),
            LinkType::ShortcutUnknown => Some(LinkType::Shortcut),
            _ => None
        }) else { return event };

        Event::Start(Tag::Link {
            id: id.clone(),
            title: title.clone(),
            dest_url: CowStr::Borrowed(""),
            link_type: repaired_link_type
        })
    }
}
