//! Which texts that are no size are marks by their place (#383): only those are surely no length, all others are judged by their words.
//! Provenance: original code.

use pdf2sc_reader::sizes::{Left, Why};

fn is_mark(text: &str, why: Why, used: bool) -> bool {
    let corners = [[0.0; 2]; 4];
    let text = text.to_string();
    Left {
        text,
        why,
        corners,
        used,
    }
    .is_of_the_sheet()
}

#[test]
fn a_mark_is_known_by_its_place() {
    for (text, why) in [
        ("3", Why::Zone),
        ("12", Why::Letter),
        ("2", Why::Flag),
        ("1.6", Why::Finish),
        ("0", Why::Nil),
    ] {
        assert!(is_mark(text, why, false), "{text}");
    }
}

#[test]
fn a_text_that_can_be_a_length_is_no_mark() {
    for (text, why) in [
        ("52.1", Why::Letter),
        ("52,1", Why::Flag),
        ("HOLE PITCH 52.07", Why::Finish),
        ("52", Why::Note),
        ("52", Why::Table),
        ("52", Why::Strange),
    ] {
        assert!(!is_mark(text, why, false), "{text}");
    }
}

/// What is asked as the general tolerance can speak of a distance all the same.
#[test]
fn a_text_that_is_asked_as_the_tolerance_is_no_mark() {
    let text = "TOLERANCE ON HOLE PITCH 52.07 \u{b1}0.1";
    for why in [Why::Note, Why::Title] {
        assert!(!is_mark(text, why, true));
    }
}
