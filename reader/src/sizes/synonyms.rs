//! Other words for the same thing: DIAMETER for DIA, THROUGH for THRU, TWO HOLES for 2 HOLES, C'BORE for ⌴, DEPTH 12 for ↧12. A text
//! is put into the form that the patterns of a size know, and no number of it changes.
//! Provenance: original code (#311); the words and their short forms: en.wikipedia.org/wiki/
//! Engineering_drawing_abbreviations_and_symbols, as named in `tests/meaning/README.md`.

use super::callouts::is_harmless;
use super::pattern::patterns;
use super::threads::CUT;

patterns! {
    CUTTING = any_case(r"^{CUT}(?: ?(?:AND|&|\+) ?{CUT})*$");
}

/// Does this word of a size say nothing that a person has to look at? DRILL makes a round hole, and THK is what a length is called.
pub fn says_no_more(word: &str) -> bool {
    is_harmless(word) || CUTTING.is(word)
}
