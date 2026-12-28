//! Which way the views of a sheet stand.
//! Provenance: port of `projection` in `web/page/linework.js`, of this repository; the symbol is new here.

use super::symbol::symbol;
use crate::Page;

/// `third` or `first`, when the texts of the page name one of them and not both, or its symbol shows one. When the two do not
/// agree, nobody knows.
pub fn projection(page: &Page) -> Option<&'static str> {
    let named = |which: &str| {
        page.texts.iter().any(|t| {
            let text = t.text.to_lowercase();
            let words: Vec<&str> = text
                .split(|c: char| !c.is_alphanumeric())
                .filter(|w| !w.is_empty())
                .collect();
            let joined = format!("{which}angle");
            words.windows(2).any(|w| w == [which, "angle"]) || words.contains(&joined.as_str())
        })
    };
    let said = match (named("third"), named("first")) {
        (true, false) => "third",
        (false, true) => "first",
        (true, true) => return None,
        (false, false) => return symbol(page),
    };
    symbol(page).is_none_or(|s| s == said).then_some(said)
}
