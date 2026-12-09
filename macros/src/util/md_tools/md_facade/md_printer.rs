//! Provider of [`MdPrinter`].

use crate::util::md_tools::md_events::UrlEvent;
use crate::util::md_tools::md_facade::*;
use crate::*;
use pulldown_cmark::Event;
use pulldown_cmark_to_cmark as cm2cm;
use pulldown_cmark_to_cmark::Error;

/// Markdown printer.
pub struct MdPrinter {}

impl MdPrinter {
    /// Prints Markdown.
    pub fn print<'a>(events: impl Iterator<Item = Event<'a>>) -> String {
        let mut md = String::new();
        let result = cm2cm::cmark(events, &mut md, MdParser::options());
        match result {
            Ok(_) => md,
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
    /// - Broken links are imported as undefined link by [`MyBrokenLinkCallback`].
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
        let reparsed_events = MdParser::parse(md).events;
        let ref_defs = reparsed_events.reference_definitions();
        let ref_def_start = ref_defs.iter().map(|x| x.1.span.start).min();
        ref_def_start.unwrap_or(md.len())
    }

    /// Repair event with undefined link.
    fn repair(event: Event) -> Event {
        let url_event = match UrlEvent::try_from(event.clone()) {
            Ok(url_event) if url_event.is_link() => url_event,
            _ => return event,
        };

        url_event.into_known().into()
    }
}
