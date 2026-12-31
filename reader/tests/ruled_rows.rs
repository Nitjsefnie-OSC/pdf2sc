//! HOLES | ±0.05 in cells with lines around them, without a heading, beside UNTOLERANCED DIMENSIONS ARE BASIC (#430): it is asked as the
//! same words in loose text are, and a real tolerance frame asks nothing. All sheets are made here. Original code.

mod common;

use common::drawn::{leader, one, others_are_sure, read, round};
use common::text;
use pdf2sc_reader::sizes::Sizes;

const NOTE: &str = "UNTOLERANCED DIMENSIONS ARE BASIC";
const BLOCK: &str = "TOLERANCES: \\2610.1";
const HIGH: f64 = 16.0;
const LEFT: f64 = 330.0;
const TOP: f64 = 150.0;

/// Rows with lines around each cell. A new line is a row, a bar the next cell.
fn ruled(words: &str, wide: f64) -> String {
    let mut out = String::new();
    for (n, row) in words.split('\n').enumerate() {
        let y = TOP - HIGH * n as f64;
        for (k, cell) in row.split('|').enumerate() {
            let x = LEFT + wide * k as f64;
            out += &format!("{x} {y} {wide} {HIGH} re S\n");
            if !cell.is_empty() {
                out += &text(cell, x + 4.0, y + 4.5);
            }
        }
    }
    out
}

/// A sheet with two lengths, a hole, the note and this.
fn sheet(more: &str) -> Sizes {
    let hole = leader("\\33012", 220.0, 250.0, 12.0);
    let all = read(&(hole + &text(NOTE, 60.0, 200.0) + more));
    others_are_sure(&all);
    all
}

fn is_basic(all: &Sizes) -> bool {
    let sizes = ["100", "50", "\u{d8}12"].map(|text| one(all, text).basic);
    all.general.basic.is_some() && all.general.questions.is_empty() && sizes == [true; 3]
}

fn is_asked(all: &Sizes) -> bool {
    let any = all.general.basic.is_some() || all.sizes.iter().any(|s| s.basic);
    !any && !all.general.questions.is_empty()
}

/// Each of them alone, and with a general tolerance in the open.
fn not_asked(rows: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for words in rows {
        for block in [String::new(), text(BLOCK, 60.0, 100.0)] {
            let all = sheet(&(ruled(words, 60.0) + &block));
            if !is_asked(&all) {
                out.push(format!("{words:?} {block:?}: {:?}", all.general));
            }
        }
    }
    out
}

#[test]
fn one_ruled_row_with_a_word_and_a_tolerance_is_asked() {
    let silent = not_asked(&[
        "HOLES|\\2610.05",
        "HOLES|H7",
        "HOLES|+0.02/0",
        "HOLES|+0.02|-0",
        "ALL HOLES|H7",
        "SHAFTS|h6",
        "OD|\\2610.05",
        "ID|H7",
        "\\330|H7",
        "A|\\2610.05",
        "BORES|12.00-12.02",
        "HOLES|PRESS FIT",
        "HOLES|REAMED|H7",
        "HOLES \\2610.05|SLOTS",
        "HOLE TOL|\\2610.05",
        "TOL|H7",
        "SQUARES|h11",
        "HOLES|TOL 0.05",
        "A|+0.02/0",
        "3.|ALL HOLES H7",
        "+0.02/0|HOLES",
        "H7|HOLES",
        "\\2610.05|HOLES",
        "1|HOLES|H7",
        "4|HOLES|\\2610.05",
    ]);
    assert!(silent.is_empty(), "{}", silent.join("\n"));
}

#[test]
fn two_ruled_rows_are_asked() {
    let silent = not_asked(&[
        "HOLES|\\2610.05\nSLOTS|\\2610.2",
        "HOLES|H7\nSHAFTS|h6",
        "HOLES|H7\nSLOTS|\\2610.2",
        "MATERIAL|STEEL\nHOLES|H7",
    ]);
    assert!(silent.is_empty(), "{}", silent.join("\n"));
}

/// A symbol in the first cell, as lines: position, flatness, or a level line for straightness.
fn symbol(name: &str, x: f64, y: f64) -> String {
    match name {
        "position" => {
            let cross = |a: f64| format!("{} {y} m {} {y} l S\n", x - a, x + a);
            let up = |a: f64| format!("{x} {} m {x} {} l S\n", y - a, y + a);
            round(x, y, 3.5) + &cross(5.5) + &up(5.5)
        }
        "flatness" => {
            let [a, b, c, d] = [x - 6.0, x + 2.0, x + 6.0, x - 2.0];
            let (low, high) = (y - 3.0, y + 3.0);
            format!("{a} {low} m {b} {low} l {c} {high} l {d} {high} l h S\n")
        }
        _ => format!("{} {y} m {} {y} l S\n", x - 6.0, x + 6.0),
    }
}

/// A letter in a circle behind the tolerance: at maximum material.
fn circled(letter: &str, x: f64, y: f64) -> String {
    text(letter, x, y) + &round(x + 3.3, y + 3.5, 6.0)
}

#[test]
fn a_real_tolerance_frame_asks_nothing() {
    let (x, y) = (LEFT + 30.0, TOP + 0.5 * HIGH);
    let at = |name: &str| symbol(name, x, y);
    let with_m = circled("M", LEFT + 60.0 + 40.0, TOP + 4.5);
    let frames = [
        ("flatness", ruled("|0.05", 60.0) + &at("flatness")),
        ("straightness", ruled("|0.05", 60.0) + &at("straight")),
        ("position", ruled("|\\3300.1|A|B|C", 60.0) + &at("position")),
        (
            "position with M",
            ruled("|\\3300.1|A|B", 60.0) + &at("position") + &with_m,
        ),
        (
            "two rows",
            ruled("|\\3300.1|A|B\n|\\3300.05|A", 60.0) + &at("position"),
        ),
        ("a shared symbol", ruled("\\3300.1|A|B\n\\3300.05|A", 60.0)),
        (
            "projected",
            ruled("|\\3300.1 P 8|A", 60.0) + &at("position"),
        ),
        ("with a limit", ruled("|0.05 MAX|A", 60.0) + &at("flatness")),
        ("in words", ruled("POSITION|0.1 MAX|A", 60.0)),
        ("flat in words", ruled("FLATNESS|0.05 MAX", 60.0)),
    ];
    for (name, frame) in frames {
        let all = sheet(&frame);
        assert!(!all.frames.is_empty(), "{name}: no frame");
        assert!(is_basic(&all), "{name}: {:?}", all.general);
    }
}

/// Neither is a field of a sheet, nor the general tolerance itself, which the note takes away.
#[test]
fn a_ruled_row_that_is_for_no_kind_of_size_asks_nothing() {
    for words in [
        "MATERIAL|H13",
        "PART NO|H7",
        "REV|H7",
        "DATE|2026-12-10",
        "HARDNESS|52\\2612 HRC",
        "HOLES|REAMED",
        "HOLES|4",
        "TOLERANCES|\\2610.1",
        ".XX|\\2610.1\n.XXX|\\2610.05",
        "ANGLES|\\2611\\260",
    ] {
        let all = sheet(&ruled(words, 60.0));
        assert!(is_basic(&all), "{words:?}: {:?}", all.general);
    }
}
