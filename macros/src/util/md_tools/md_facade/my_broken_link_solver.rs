//! Provider of [`MyBrokenLinkCallback`]

use pulldown_cmark::{BrokenLink, BrokenLinkCallback, CowStr};

/// Broken link callback.
///
/// # Backgrounds
///
/// This is necessary at Rustdoc API style link that has no URL definition.
/// As Default, they are translated to text like `\[link\]`. On the other hand,
/// If you use this callback, those links are treated as undefined links.
pub(crate) struct MyBrokenLinkCallback();

impl<'a> BrokenLinkCallback<'a> for MyBrokenLinkCallback {
    fn handle_broken_link(&mut self, _link: BrokenLink<'a>) -> Option<(CowStr<'a>, CowStr<'a>)> {
        Some((CowStr::Borrowed(""), CowStr::Borrowed("")))
    }
}
