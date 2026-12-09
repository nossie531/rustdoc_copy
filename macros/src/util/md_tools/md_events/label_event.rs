//! Provider of [`LabelEvent`].

use pulldown_cmark::Event;

/// Markdown event with label.
pub struct LabelEvent<'a>(Event<'a>);

impl<'a> LabelEvent<'a> {
    /// Creates an instance with given text.
    pub fn with_text(mut self, value: &str) -> Self {
        *match &mut self.0 {
            Event::Text(x) | Event::Code(x) => x,
            _ => unreachable!(),
        } = value.to_string().into();

        self
    }

    pub fn text(&self) -> &str {
        match &self.0 {
            Event::Text(x) | Event::Code(x) => x,
            _ => unreachable!(),
        }
    }
}

impl<'a> From<LabelEvent<'a>> for Event<'a> {
    fn from(value: LabelEvent<'a>) -> Self {
        value.0
    }
}

impl<'a> TryFrom<Event<'a>> for LabelEvent<'a> {
    type Error = Event<'a>;
    fn try_from(value: Event<'a>) -> Result<Self, Self::Error> {
        match value {
            Event::Text(_) | Event::Code(_) => Ok(Self(value)),
            _ => Err(value),
        }
    }
}
