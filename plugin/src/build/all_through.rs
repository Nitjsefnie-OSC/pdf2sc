//! The note ALL HOLES THROUGH of a sheet (#211): it counts for each hole that has no depth of its own, as THRU beside its size does.
//! A note with an exception counts for none: then each hole is asked about as before. What speaks of a depth against it, unseen.rs
//! looks for, by one rule for the holes with the note and without it.
//! Provenance: original code; the rule is that of issue #211 of this repository.

use super::Given;
use crate::file::{File, Kind};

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

/// Such as the one before a note: `2. ALL HOLES THROUGH`.
fn is_number(word: &str) -> bool {
    word.chars().all(|c| c.is_ascii_digit())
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
    let from = usize::from(words.first().is_some_and(|w| is_number(w)));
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

/// `beside`: these are the words beside a size. The reader joins them from several texts, so the exception can stand anywhere.
fn takes_out(text: &str, beside: bool) -> bool {
    let words = words(text);
    let from = usize::from(words.first().is_some_and(|w| is_number(w)));
    let last = if beside { words.len() } else { from + 1 };
    let begins = |i: usize| {
        let rest = &words[i..];
        let is = rest.first().is_some_and(|w| EXCEPT.contains(&w.as_str()));
        is && behind_unless(rest).is_none()
    };
    (from..last.min(words.len())).any(begins)
}

/// The note of this sheet, when it counts. An exception takes it back wherever the reader has put it: also beside a size, or in a
/// note about a thread.
pub fn note(file: &File) -> Option<&str> {
    let all = file.dimensions.iter();
    let beside = all.clone().filter_map(|d| d.words.as_ref());
    let notes = all.filter(|d| d.kind == Kind::Note);
    let mut texts = notes.filter_map(|d| d.text.as_ref()).chain(&file.texts);
    let is_out = beside.into_iter().any(|t| takes_out(t, true));
    if is_out || texts.clone().any(|t| takes_out(t, false)) {
        return None;
    }
    texts.find(|t| says_all_through(t)).map(String::as_str)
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
        for text in [
            "EXCEPT \u{d8}8",
            "3. EXCEPT \u{d8}8",
            "UNLESS TAPPED",
            "BUT NOT THE SLOT",
        ] {
            assert!(takes_out(text, false), "{text}");
        }
        for text in ["UNLESS OTHERWISE SPECIFIED TOLERANCES \u{b1}.01", "STEEL"] {
            assert!(!takes_out(text, false) && !takes_out(text, true), "{text}");
        }
        // Beside a size it can stand behind other words.
        let joined = "H7 EXCEPT \u{d8}8";
        assert!(takes_out(joined, true) && !takes_out(joined, false));
    }
}
