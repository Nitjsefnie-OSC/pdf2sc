//! Which way the views of a sheet stand.
//! Provenance: port of `projection` in `web/page/linework.js`, of this repository.

use crate::Page;

/// `third` or `first`, when the texts of the page name one of them and not both.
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
    match (named("third"), named("first")) {
        (true, false) => Some("third"),
        (false, true) => Some("first"),
        _ => None,
    }
}
