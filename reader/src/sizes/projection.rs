//! Which way the views of a sheet stand.
//! Provenance: port of `projection` in `web/page/linework.js`, of this repository; the symbol is new here.

use super::symbol::symbol;
use crate::Page;

/// Do the texts of the page name the third angle, and the first?
fn named(page: &Page) -> [bool; 2] {
    ["third", "first"].map(|which| {
        page.texts.iter().any(|t| {
            let text = t.text.to_lowercase();
            let words: Vec<&str> = text
                .split(|c: char| !c.is_alphanumeric())
                .filter(|w| !w.is_empty())
                .collect();
            let joined = format!("{which}angle");
            words.windows(2).any(|w| w == [which, "angle"]) || words.contains(&joined.as_str())
        })
    })
}

impl Page {
    /// Which way its views stand, `third` or `first`, when its texts name one of them and not both. A word wins over a drawn
    /// symbol, which only counts when no word names either.
    pub fn projection(&self) -> Option<&'static str> {
        match named(self) {
            [true, false] => Some("third"),
            [false, true] => Some("first"),
            [true, true] => None,
            [false, false] => symbol(self),
        }
    }

    /// Is a drawn symbol all that says it, and no word?
    pub fn projection_is_drawn(&self) -> bool {
        named(self) == [false, false] && symbol(self).is_some()
    }
}
