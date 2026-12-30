//! The rows of a note at a hole: each number is kept, and a word that is not known is said. Provenance: original code; the
//! forms of the notes are those of docs/standards/RULES.md, rules 62, 72, 73, 79, 171, 174 and 183.

use pdf2sc_features::{Mouth, Row, rows};
use pdf2sc_sheet::Unit;

fn one(text: &str) -> Row {
    let all = rows(text);
    assert_eq!(all.len(), 1, "{text}: {all:?}");
    all[0].clone()
}

#[test]
fn a_hole_with_its_diameter_through_or_so_deep() {
    let through = one("4X Ø.281 THRU");
    assert_eq!((through.diameter, through.through), (Some(0.281), true));
    let deep = one("Ø9 ↧12");
    assert_eq!(
        (deep.diameter, deep.deep, deep.through),
        (Some(9.0), Some(12.0), false)
    );
    assert_eq!(one("⌀9 12 DEEP").deep, Some(12.0));
}

#[test]
fn a_counterbore_keeps_its_diameter_and_its_depth() {
    let all = rows("Ø10.3 THRU ⌴ Ø17.5 ↧9.5");
    assert_eq!(all.len(), 2);
    assert_eq!(
        (all[0].diameter, all[0].through, all[0].mouth),
        (Some(10.3), true, None)
    );
    assert_eq!(all[1].mouth, Some(Mouth::Counterbore));
    assert_eq!((all[1].diameter, all[1].deep), (Some(17.5), Some(9.5)));
    assert!(!all[1].through);
}

#[test]
fn a_countersink_keeps_its_diameter_and_its_angle() {
    let all = rows("Ø6.6 THRU ⌵ Ø12.6 X 90°");
    assert_eq!(all[1].mouth, Some(Mouth::Countersink));
    assert_eq!((all[1].diameter, all[1].angle), (Some(12.6), Some(90.0)));
}

#[test]
fn a_spotface_is_a_mouth_of_its_own() {
    let all = rows("Ø9 THRU SF Ø20");
    assert_eq!(
        (all[1].mouth, all[1].diameter),
        (Some(Mouth::Spotface), Some(20.0))
    );
}

#[test]
fn a_thread_keeps_its_name_its_pitch_and_its_depth() {
    let metric = one("M8x1.25 - 6H ↧12");
    let thread = metric.thread.expect("a thread");
    assert_eq!(
        (thread.name.as_str(), thread.nominal, thread.pitch),
        ("M8", Some(8.0), Some(1.25))
    );
    assert_eq!(metric.deep, Some(12.0));
    assert!(!metric.unknown);
    let inch = one(".190-32 UNF-2B").thread.expect("a thread");
    assert_eq!(
        (inch.name.as_str(), inch.nominal),
        ("0.19-32 UNF", Some(0.19))
    );
    assert!(one("M6 LH").thread.expect("a thread").left_hand);
}

#[test]
fn it_ends_in_the_part_whatever_else_the_row_says() {
    let row = one("Ø5 DO NOT BREAK THRU");
    assert!(row.blind && !row.through);
    assert!(one("Ø5 BLIND").blind);
}

#[test]
fn the_far_side_and_a_circle_of_holes() {
    assert!(one("Ø7 THRU FAR SIDE").far_side);
    let circle = one("Ø68 B.C.");
    assert!(circle.circle);
    assert_eq!(circle.diameter, Some(68.0));
}

#[test]
fn a_word_that_is_not_known_is_said() {
    assert!(one("Ø6 HELICOIL").unknown);
    assert!(!one("Ø6 THRU").unknown);
    // It says nothing about the shape of the hole (docs/decisions/301-plain-parts.md).
    assert!(!one("Ø6 REAM THRU").unknown);
}

#[test]
fn a_text_of_any_kind_ends_without_a_panic() {
    for text in [
        "",
        "Ø",
        "↧",
        "M",
        "MxØ/×",
        "9999999999999999999999999999999999999999 DEEP",
        "⌴⌴⌵⌵ SF SF",
        "..,,..",
    ] {
        assert!(!rows(text).is_empty());
    }
}

#[test]
fn a_depth_with_a_fraction_or_a_unit_of_its_own() {
    let deep = |text: &str| {
        let row = one(text);
        (row.deep, row.deep_unit, row.blind)
    };
    assert_eq!(deep("Ø1/2 ↧ 3/8"), (Some(0.375), None, false));
    assert_eq!(deep("Ø1/2 X 1 3/8 DEEP"), (Some(1.375), None, false));
    assert_eq!(deep("Ø.5X.25 DEEP"), (Some(0.25), None, false));
    assert_eq!(deep("Ø9 X 6 DEEP 2 PLACES"), (Some(6.0), None, false));
    let (mm, inch) = (Some(Unit::Mm), Some(Unit::Inch));
    assert_eq!(deep("Ø.500 X 6 MM DEEP"), (Some(6.0), mm, false));
    assert_eq!(deep("Ø9 ↧ .25\""), (Some(0.25), inch, false));
    // A word for a depth without its number: it ends in the part, and nobody knows where.
    assert_eq!(deep("Ø9 DEEP"), (None, None, true));
    let whole = one("Ø1/2\" THRU");
    assert_eq!((whole.diameter, whole.diameter_unit), (Some(0.5), inch));
}

#[test]
fn of_two_depths_in_one_row_the_deepest_counts_and_it_says_so() {
    let row = one("Ø5 ↧16 ↧6");
    assert_eq!((row.deep, row.unknown), (Some(16.0), true));
}

#[test]
fn a_thread_with_a_fraction_keeps_its_size() {
    let thread = one("1/4-20 UNC-2B THRU").thread.expect("a thread");
    assert_eq!(
        (thread.name.as_str(), thread.nominal),
        ("0.25-20 UNC", Some(0.25))
    );
}
