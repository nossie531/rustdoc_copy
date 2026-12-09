//! Provider of [`UrlEvent`].

use pulldown_cmark::{CowStr, Event, LinkType, Tag};

/// Markdown event with URL.
pub struct UrlEvent<'a>(Event<'a>);

impl<'a> UrlEvent<'a> {
    /// Creates a new instance with link type inline.
    pub fn into_inlined(self) -> Self {
        let link_type = match self.link_type() {
            LinkType::Reference => LinkType::Inline,
            LinkType::Collapsed => LinkType::Inline,
            LinkType::Shortcut => LinkType::Inline,
            x => x,
        };

        self.with_link_type(link_type)
    }

    /// Creates a new instance with link type unknown.
    pub fn into_unknown(self) -> Self {
        let link_type = match self.link_type() {
            LinkType::Reference => LinkType::ReferenceUnknown,
            LinkType::Collapsed => LinkType::CollapsedUnknown,
            LinkType::Shortcut => LinkType::ShortcutUnknown,
            LinkType::Inline => LinkType::ShortcutUnknown,
            x => x,
        };

        self.with_link_type(link_type).with_dest_url("")
    }

    /// Creates a new instance with link type known.
    pub fn into_known(self) -> Self {
        let link_type = match self.link_type() {
            LinkType::ReferenceUnknown => LinkType::Reference,
            LinkType::CollapsedUnknown => LinkType::Collapsed,
            LinkType::ShortcutUnknown => LinkType::Shortcut,
            x => x,
        };

        self.with_link_type(link_type)
    }

    /// Creates a new instance with given ID.
    pub fn with_id(mut self, value: &str) -> Self {
        *match self.tag_mut() {
            Tag::Link { id, .. } | Tag::Image { id, .. } => id,
            _ => unreachable!(),
        } = value.to_string().into();

        self
    }

    /// Creates a new instance with given link type.
    pub fn with_link_type(mut self, value: LinkType) -> Self {
        *match self.tag_mut() {
            Tag::Link { link_type, .. } | Tag::Image { link_type, .. } => link_type,
            _ => unreachable!(),
        } = value;

        self
    }

    /// Creates a new instance with given destination URL.
    pub fn with_dest_url(mut self, value: &str) -> Self {
        *match self.tag_mut() {
            Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. } => dest_url,
            _ => unreachable!(),
        } = value.to_string().into();

        self
    }

    /// Returns `true` if URL is for link.
    pub fn is_link(&self) -> bool {
        matches!(self.tag_ref(), Tag::Link { .. })
    }

    /// Returns link type.
    pub fn link_type(&self) -> LinkType {
        match self.tag_ref() {
            Tag::Link { link_type, .. } | Tag::Image { link_type, .. } => *link_type,
            _ => unreachable!(),
        }
    }

    /// Returns destination URL.
    pub fn dest_url(&self) -> CowStr<'a> {
        match self.tag_ref() {
            Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. } => dest_url.clone(),
            _ => unreachable!(),
        }
    }

    /// Returns reference ID.
    pub fn id(&self) -> CowStr<'a> {
        match self.tag_ref() {
            Tag::Link { id, .. } | Tag::Image { id, .. } => id.clone(),
            _ => unreachable!(),
        }
    }

    fn tag_ref(&self) -> &Tag<'a> {
        match &self.0 {
            Event::Start(x) => x,
            _ => unreachable!(),
        }
    }

    fn tag_mut(&mut self) -> &mut Tag<'a> {
        match &mut self.0 {
            Event::Start(x) => x,
            _ => unreachable!(),
        }
    }
}

impl<'a> From<UrlEvent<'a>> for Event<'a> {
    fn from(value: UrlEvent<'a>) -> Self {
        value.0
    }
}

impl<'a> TryFrom<Event<'a>> for UrlEvent<'a> {
    type Error = Event<'a>;
    fn try_from(value: Event<'a>) -> Result<Self, Self::Error> {
        match value {
            Event::Start(Tag::Link { .. } | Tag::Image { .. }) => Ok(Self(value)),
            _ => Err(value),
        }
    }
}
