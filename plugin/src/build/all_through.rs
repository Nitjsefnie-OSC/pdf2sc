//! The note ALL HOLES THROUGH of a sheet (#211): it counts for each hole that has no depth of its own, as THRU beside its size does.
//! A note with an exception, or beside a text that speaks of a depth, counts for none: then each hole is asked about as before.
//! Provenance: original code; the rule is that of issue #211 of this repository.

use super::Given;
use super::speaks::speaks_of_a_depth;
use crate::file::{About, File, Kind};

/// What can stand between ALL HOLES and THROUGH.
const BETWEEN: [&str; 8] = [
    "ARE", "TO", "BE", "GO", "DRILL", "DRILLED", "BORED", "REAMED",
];
const THROUGH: [&str; 3] = ["THRU", "THROUGH", "THRO"];
const SPECIFIED: [&str; 5] = ["SPECIFIED", "NOTED", "STATED", "SHOWN", "INDICATED"];
/// How a row begins that takes something out of the note above it.
const EXCEPT: [&str; 5] = ["EXCEPT", "EXCEPTING", "EXCLUDING", "BUT", "UNLESS"];

fn words(text: &str) -> Vec<String> {
    let upper = text.to_uppercase();
    let all = upper.split(|c: char| !c.is_alphanumeric());
    all.filter(|w| !w.is_empty()).map(String::from).collect()
}

/// What stands behind UNLESS OTHERWISE SPECIFIED. These words take nothing out: a hole with a depth keeps it anyway.
fn behind_unless(words: &[String]) -> Option<&[String]> {
    match words {
        [a, b, c, rest @ ..] if a == "UNLESS" && b == "OTHERWISE" => {
            SPECIFIED.contains(&c.as_str()).then_some(rest)
        }
        _ => None,
    }
}

/// Whether the whole text is such a note, also with its number: `2. ALL HOLES THROUGH`.
pub fn says_all_through(text: &str) -> bool {
    let words = words(text);
    let is_number = |w: &String| w.chars().all(|c| c.is_ascii_digit());
    let from = usize::from(words.first().is_some_and(is_number));
    let rest = &words[from..];
    let [all, holes, rest @ ..] = behind_unless(rest).unwrap_or(rest) else {
        return false;
    };
    let is_between = |w: &&String| BETWEEN.contains(&w.as_str());
    let [through, rest @ ..] = &rest[rest.iter().take_while(is_between).count()..] else {
        return false;
    };
    let ends = rest.is_empty() || behind_unless(rest).is_some_and(<[String]>::is_empty);
    all == "ALL" && holes == "HOLES" && THROUGH.contains(&through.as_str()) && ends
}

fn takes_out(text: &str) -> bool {
    let words = words(text);
    let begins = words.first().is_some_and(|w| EXCEPT.contains(&w.as_str()));
    begins && behind_unless(&words).is_none()
}

/// The note of this sheet, when it counts.
pub fn note(file: &File) -> Option<&str> {
    let notes = file.dimensions.iter().filter(|d| d.kind == Kind::Note);
    let others = notes.filter(|d| !matches!(d.about, Some(About::Depth | About::Thread)));
    let texts = others.filter_map(|d| d.text.as_ref()).chain(&file.texts);
    let mut found = None;
    for text in texts {
        if speaks_of_a_depth(text, false) || takes_out(text) {
            return None;
        }
        if says_all_through(text) {
            found = found.or(Some(text.as_str()));
        }
    }
    found
}

/// Whether such a note can be about this size: a round without a depth or another word of its own.
pub fn is_meant(one: &Given) -> bool {
    let round = matches!(one.kind, Kind::Diameter | Kind::Radius);
    round && one.depth.is_none() && !one.wider && one.other.is_none()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_note_about_all_holes_counts() {
        for text in [
            "2. ALL HOLES THROUGH",
            "ALL HOLES THRU",
            "all holes thru.",
            "3) ALL HOLES TO BE DRILLED THROUGH",
            "ALL HOLES THRU UNLESS OTHERWISE SPECIFIED",
            "UNLESS OTHERWISE NOTED, ALL HOLES ARE THROUGH",
        ] {
            assert!(says_all_through(text), "{text}");
        }
        for text in [
            "ALL HOLES NOT THRU",
            "ALL HOLES THRU EXCEPT \u{d8}8",
            "ALL HOLES THRU UNLESS TAPPED",
            "ALL HOLES THRU ONE WALL",
            "ALL HOLES 5 DEEP",
            "ALL HOLES",
            "HOLES THRU",
            "ALL SLOTS THRU",
            "DRILL THRU",
            "2.",
            "",
        ] {
            assert!(!says_all_through(text), "{text}");
        }
    }

    #[test]
    fn an_exception_in_another_row_counts_too() {
        for text in ["EXCEPT \u{d8}8", "UNLESS TAPPED", "BUT NOT THE SLOT"] {
            assert!(takes_out(text), "{text}");
        }
        for text in ["UNLESS OTHERWISE SPECIFIED TOLERANCES \u{b1}.01", "STEEL"] {
            assert!(!takes_out(text), "{text}");
        }
    }
}
