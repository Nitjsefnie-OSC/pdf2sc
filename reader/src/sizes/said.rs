//! A scale in words: SCALE 1:2, FULL SIZE.
//! Provenance: port of `scaleOf` in `web/page/read-words.js`, of this repository.

use super::pattern::patterns;
use super::rows::is_month;

patterns! {
    FULL = any_case(r"\b(?:FULL SIZE|FULL SCALE)\b");
    HALF = any_case(r"\bHALF (?:SIZE|SCALE)\b");
    SCALE = any_case(r"^(?:.*\bSCALE\b ?[:=]? ?|\(?)(\d+(?:\.\d+)?) ?[:/] ?(\d+(?:\.\d+)?)\)?(?=$|[ ,;])");
    SLASH = new(r"^\(?\d+(?:\.\d+)? ?/");
}

/// A scale in words: `of` on the paper for `to` of the part.
#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    pub of: f64,
    pub to: f64,
    pub text: String,
    /// 1/2 can be a scale, and also the first of two sheets.
    pub slash: bool,
}

pub fn scale_of(text: &str) -> Option<Said> {
    if is_month(text) {
        return None;
    }
    let words = |to| Said {
        of: 1.0,
        to,
        text: text.trim().into(),
        slash: false,
    };
    if FULL.is(text) {
        return Some(words(1.0));
    }
    if HALF.is(text) {
        return Some(words(2.0));
    }
    let m = SCALE.find(text)?;
    let (of, to) = (m.group(1)?, m.group(2)?);
    let said = Said {
        of: of.parse().ok()?,
        to: to.parse().ok()?,
        text: format!("{of}:{to}"),
        slash: SLASH.is(text),
    };
    (said.of > 0.0 && said.to > 0.0).then_some(said)
}
