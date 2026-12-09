use pulldown_cmark::{Event, Tag, TagEnd};

/// Returns `true` if event is link start.
pub fn is_link_start(event: &Event) -> bool {
    matches!(event, Event::Start(Tag::Link { .. } | Tag::Image { .. }))
}

/// Returns `true` if event is link end.
pub fn is_link_end(event: &Event) -> bool {
    matches!(event, Event::End(TagEnd::Link | TagEnd::Image))
}
