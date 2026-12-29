//! A chamfer as a note: .06 X 45°, .06 CHAM. Its text stays as it is, and what it leaves open asks.
//! Provenance: `is_chamfer` and what a bare 6X 20° asks are ports of `parts` in `web/page/read-words.js`, of this repository; the
//! rest is original code (#311).

use super::doubt::{Doubt, Word};
use super::measure::NUMBER;
use super::odd::Odd;
use super::pattern::patterns;
use super::reading::{About, Reading, Sort};

patterns! {
    CHAMFER = new(r"^(?:\d{{1,3}} ?[X×] ?)?(?:{NUMBER} ?[X×] ?{NUMBER} ?°|\d*[./,]\d+ ?[X×] ?{NUMBER})(?: .*)?$|CHAM");
    SOME_ANGLES = new(r"^\d{{1,3}} ?[X×] ?[\d.,]+ ?°$");
    /// How often it is there: 4X .06 X 45°, .06 X 45° 4 PLACES.
    COUNT = new(r"^\d{{1,3}} ?[X×] ?(?=[\d.,/ ]+ ?(?:[X×]|CHAM))|\(?\b\d{{1,3}} ?(?:[X×](?! ?[\d.])|(?:PLACES?|PLCS?|PL|EDGES|CORNERS|HOLES)\b)\.?\)?");
    TYPICAL = new(r"\bTYP(?:ICAL)?\b");
    ENDS = new(r"\b(?:EACH|BOTH) (?:ENDS?|SIDES?)\b");
    MOST = new(r"\bMAX\b");
    LEAST = new(r"\bMIN\b");
    NUMBERS = new(r"{NUMBER}");
}

/// `up`: the text in capital letters.
pub fn is_chamfer(up: &str) -> bool {
    CHAMFER.is(up)
}

/// `text`: all that the note says, also the limits beside it.
pub fn chamfer(up: &str, text: String) -> Reading {
    let mut read = Reading::new(Sort::Note(About::Other), text);
    if SOME_ANGLES.is(up) {
        read.doubt(Doubt::MaybeChamfer("an angle that is there several times"));
    } else if !up.contains('°') && !up.contains("CHAM") {
        read.doubt(Doubt::MaybeChamfer("two sizes"));
    }
    if TYPICAL.is(up) && !COUNT.is(up) {
        read.doubt(Doubt::Word(Word::Typical));
    }
    if let Some(ends) = ENDS.find(up) {
        read.doubt(Doubt::Odd(Odd::Ends(ends.all())));
    }
    if MOST.is(up) {
        read.doubt(Doubt::Word(Word::AtMost));
    }
    if LEAST.is(up) {
        read.doubt(Doubt::Word(Word::AtLeast));
    }
    if up.contains("CHAM") && NUMBERS.all(&COUNT.without(up)).len() == 1 {
        read.doubt(Doubt::Odd(match up.contains('°') {
            true => Odd::NoLength,
            false => Odd::NoAngle,
        }));
    }
    read
}

#[cfg(test)]
mod tests {
    use super::{chamfer, is_chamfer};

    #[test]
    fn a_whole_chamfer_asks_nothing() {
        for text in [
            ".06 X 45°",
            "4X .06 X 45°",
            ".06 X 45° 4 PLACES",
            ".06 X 45° TYP 4 PLCS",
            "CHAMFER .06 X 45°",
            "4X 1/16 X 45° CHAM",
        ] {
            assert!(is_chamfer(text), "{text}");
            let read = chamfer(text, text.into());
            assert!(read.doubts.is_empty(), "{text}: {:?}", read.doubts);
        }
    }

    #[test]
    fn what_it_leaves_open_asks() {
        for text in [
            ".06 X 45° TYP",
            ".06 X 45° (TYP)",
            ".05 X 45° EACH END",
            ".05 X 45° BOTH ENDS",
            ".06 X 45° MAX",
            ".06 CHAM",
            "2X .06 CHAM",
            "CHAM 45°",
            "6X 20°",
        ] {
            assert!(is_chamfer(text), "{text}");
            assert_eq!(chamfer(text, text.into()).doubts.len(), 1, "{text}");
        }
    }
}
