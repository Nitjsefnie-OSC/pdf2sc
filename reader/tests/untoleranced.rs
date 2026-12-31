//! UNTOLERANCED DIMENSIONS ARE BASIC (#430): then no plain size has the general tolerance of the title block. The usual forms of the
//! note, notes that say something else, and what leaves it open. All sheets are made here. Original code.

mod common;

use common::drawn::{length, one, others_are_sure, read, sizes_of};
use common::holes::{HEADS, ROWS, origin, plate, table};
use common::{text, with};
use pdf2sc_reader::sizes::{General, Open, Sizes};

const NOTE: &str = "UNTOLERANCED DIMENSIONS ARE BASIC";
const BLOCK: &str = "TOLERANCES: \\2610.1";

/// Lines of a list of notes, one below the other. An empty one is a gap.
fn notes(lines: &[&str]) -> String {
    let rows = lines.iter().enumerate().filter(|(_, t)| !t.is_empty());
    rows.map(|(i, t)| text(t, 60.0, 200.0 - 13.0 * i as f64))
        .collect()
}

/// These notes on the sheet with a general tolerance far from them.
fn with_block(lines: &[&str]) -> Sizes {
    let all = read(&(notes(lines) + &text(BLOCK, 400.0, 40.0)));
    others_are_sure(&all);
    all
}

fn are_basic(all: &Sizes) -> [bool; 2] {
    ["100", "50"].map(|t| one(all, t).basic)
}

fn is_basic(lines: &[&str]) {
    let all = with_block(lines);
    let g = &all.general;
    assert!(g.basic.is_some(), "{lines:?}: {g:?}");
    assert!(g.rules.is_empty() && g.questions.is_empty() && !g.sure());
    assert!(g.text.contains("0.1"), "it says what is not used: {g:?}");
    assert_eq!(are_basic(&all), [true; 2], "{lines:?}");
}

fn stays_general(lines: &[&str]) {
    let all = with_block(lines);
    let g = &all.general;
    assert!(g.sure() && g.basic.is_none(), "{lines:?}: {g:?}");
    assert_eq!(g.rules[0].tolerance.upper, 0.1);
    assert_eq!(are_basic(&all), [false; 2], "{lines:?}");
}

fn is_open(lines: &[&str]) -> General {
    let all = with_block(lines);
    let g = &all.general;
    assert!(!g.sure() && g.basic.is_none(), "{lines:?}: {g:?}");
    assert!(!g.questions.is_empty(), "{lines:?}: nobody asks");
    assert_eq!(are_basic(&all), [false; 2], "{lines:?}");
    all.general
}

#[test]
fn the_usual_forms_take_the_general_tolerance_away() {
    is_basic(&[NOTE]);
    is_basic(&["NOTES:", "1. UNTOLERANCED DIMENSIONS ARE BASIC."]);
    is_basic(&["ALL UNTOLERANCED DIMENSIONS ARE BASIC"]);
    is_basic(&["UNTOLERANCED DIMENSIONS", "ARE BASIC"]);
    is_basic(&["2. ALL UNTOLERANCED", "DIMENSIONS ARE BASIC.", "3. DEBURR"]);
    is_basic(&["UNLESS OTHERWISE SPECIFIED:", NOTE, "BREAK SHARP EDGES"]);
    is_basic(&[
        "1. BREAK SHARP EDGES",
        "2. UNTOLERANCED DIMENSIONS ARE BASIC",
        "3. FOR FINISH SEE BLOCK",
    ]);
}

#[test]
fn it_holds_also_right_beside_the_tolerance_and_without_one() {
    let near = read(&notes(&[NOTE, "GENERAL TOLERANCE \\2610.1"]));
    assert!(near.general.basic.is_some(), "{:?}", near.general);
    assert_eq!(are_basic(&near), [true; 2]);
    let alone = read(&notes(&[NOTE]));
    assert!(alone.general.basic.is_some() && alone.general.text.is_empty());
    assert_eq!(are_basic(&alone), [true; 2]);
}

#[test]
fn a_size_with_limits_of_its_own_keeps_them() {
    let own = length("40 \\2610.2", 60.0, 280.0, 80.0) + &length("60 MAX", 340.0, 280.0, 120.0);
    let all = read(&(own + &notes(&[NOTE]) + &text(BLOCK, 400.0, 40.0)));
    let of = |value: f64| {
        let found = all.sizes.iter().find(|s| s.value == Some(value));
        found.unwrap_or_else(|| panic!("no {value}: {all:#?}"))
    };
    assert_eq!(of(40.0).tolerance.map(|t| t.upper), Some(0.2));
    assert!(!of(40.0).basic && !of(60.0).basic, "{all:#?}");
    assert_eq!(are_basic(&all), [true; 2]);
}

#[test]
fn the_sizes_of_a_table_of_holes_are_basic_too() {
    let sheet = plate() + &origin() + &table(HEADS, &ROWS);
    let plain = sizes_of(&with(&sheet));
    let noted = sizes_of(&with(&(sheet + &text(NOTE, 60.0, 30.0))));
    assert!(plain.holes.is_some() && noted.holes.is_some());
    assert_eq!(plain.sizes.len(), noted.sizes.len());
    assert!(plain.sizes.iter().all(|s| !s.basic));
    assert!(noted.sizes.iter().all(|s| s.basic), "{:#?}", noted.sizes);
}

#[test]
fn a_note_about_something_else_changes_nothing() {
    stays_general(&["BASIC DIMENSIONS ARE IN BOXES"]);
    stays_general(&["DIMENSIONS SHOWN IN", "BOXES ARE BASIC"]);
    // A value for the same sizes, without the word tolerance: that is asked, as before.
    let g = is_open(&["UNTOLERANCED DIMENSIONS \\2610.1"]);
    assert!(g.questions.iter().all(|q| q.why == Open::Alone), "{g:?}");
}

#[test]
fn a_note_that_can_be_for_some_sizes_is_asked() {
    for lines in [
        &["SIZES WITHOUT A TOLERANCE ARE BASIC"][..],
        &["ALL DIMENSIONS ARE BASIC"],
        &["UNTOLERANCED DIMENSIONS LOCATING", "HOLES ARE BASIC"],
        &[NOTE, "EXCEPT ON PART 2"],
        &["FOR THE HOLE PATTERN,", NOTE],
        &["UNTOLERANCED DIMENSIONS ARE NOT BASIC"],
    ] {
        is_open(lines);
    }
}

#[test]
fn what_speaks_against_the_note_is_asked() {
    let holes = is_open(&[NOTE, "", "", "HOLES \\2610.05"]);
    assert!(holes.questions.iter().any(|q| q.text.contains("HOLES")));
    let two = read(&notes(&[NOTE, "", "", "UNTOLERANCED DIMENSIONS \\2610.1"])).general;
    assert!(two.basic.is_none(), "{two:?}");
    assert!(two.questions.iter().any(|q| q.why == Open::Two), "{two:?}");
    let angles = notes(&[NOTE]) + &text("ANGLES \\2611\\260", 400.0, 40.0);
    let angles = read(&angles).general;
    assert!(angles.basic.is_none(), "{angles:?}");
    let named = |g: &General| g.questions.iter().any(|q| q.text.contains("ANGLES"));
    assert!(named(&angles), "{angles:?}");
}

/// Two values in the title block are only about what does not hold now.
#[test]
fn a_general_tolerance_that_is_not_clear_in_itself_asks_nothing_more() {
    let more = text("TOLERANCES: \\2610.3", 400.0, 25.0);
    let all = read(&(notes(&[NOTE]) + &text(BLOCK, 400.0, 60.0) + &more));
    assert!(all.general.basic.is_some(), "{:?}", all.general);
}

#[test]
fn a_note_in_the_list_of_changes_is_asked() {
    let row = |y: f64, all: [&str; 3]| {
        let all = all.iter().zip([330.0, 370.0, 560.0]);
        all.map(|(t, x)| text(t, x, y)).collect::<String>()
    };
    let list = row(120.0, ["REV", "DESCRIPTION", "DATE"]) + &row(106.0, ["B", NOTE, "2026-12-01"]);
    let all = read(&(list + &text(BLOCK, 60.0, 30.0)));
    let g = &all.general;
    assert!(g.questions.iter().any(|q| q.why == Open::Changes), "{g:?}");
    assert_eq!(are_basic(&all), [false; 2]);
}
