//! A scale in words: SCALE 1:2, FULL SIZE.
//! Provenance: port of `scaleOf` in `web/page/read-words.js`, of this repository.

use super::pattern::patterns;

patterns! {
    FULL = any_case(r"\b(?:FULL SIZE|FULL SCALE)\b");
    HALF = any_case(r"\bHALF (?:SIZE|SCALE)\b");
    SCALE = any_case(r"^(?:.*\b(?:SCALE|MA(?:SS|ß)STAB|[EÉ]CHELLE|SKALA|ESCALA)\b ?[:=]? ?|\(?)(\d+(?:\.\d+)?) ?[:/] ?(\d+(?:\.\d+)?)\)?(?=$|[ ,;])");
    /// The word that names a scale: English, German, French, Polish and Spanish.
    WORD = any_case(r"\b(?:SCALE|MA(?:SS|ß)STAB|[EÉ]CHELLE|SKALA|ESCALA)\b");
    /// The sheet says that it is not drawn to scale: NOT TO SCALE, NTS, SCALE: NONE. DO NOT SCALE DRAWING says something else:
    /// that nobody may measure the paper, whatever its scale is.
    NONE = any_case(r"^(?:(?:(?:DRAWING|DWG) )?(?:SCALE|MA(?:SS|ß)STAB|[EÉ]CHELLE|SKALA|ESCALA) ?[:=]? ?(?:NONE|N\.?T\.?S\.?|NOT TO SCALE|OHNE)|(?:(?:DRAWING|DWG|VIEWS?) (?:IS |ARE )?)?NOT (?:DRAWN )?TO SCALE|N\.?T\.?S\.?|OHNE MA(?:SS|ß)STAB|NICHT MA(?:SS|ß)STÄBLICH)\.?$");
    /// A ratio and nothing else, with a colon: 1:2. With a stroke it can be a fraction of an inch.
    BARE = new(r"^\d+(?:\.\d+)? ?: ?\d+(?:\.\d+)?$");
    /// The name of one view: DETAIL A, SECTION B-B, VIEW C, SCHNITT A-A.
    VIEW = any_case(r"^(?:DETAIL|SECTION|VIEW|SCHNITT|ANSICHT|EINZELHEIT)S? [A-Z\d]{{1,2}}(?: ?- ?[A-Z\d]{{1,2}})?\b");
    /// 12/2026 says when a sheet was drawn (#115). Behind the word SCALE the same numbers are a scale.
    MONTH = new(r"^(?:0?[1-9]|1[0-2]) ?/ ?(?:19|20)\d\d$");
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

/// Does the text have the word for a scale?
pub fn names_scale(text: &str) -> bool {
    WORD.is(text)
}

/// Does it say that the sheet has no scale?
pub fn says_none(text: &str) -> bool {
    NONE.is(text.trim())
}

/// 1:2 alone.
pub fn is_bare(text: &str) -> bool {
    BARE.is(text.trim())
}

/// Does the text begin with the name of one view?
pub fn names_view(text: &str) -> bool {
    VIEW.is(text.trim())
}

/// A month and its year, and nothing else.
pub fn is_month(text: &str) -> bool {
    MONTH.is(text.trim())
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
