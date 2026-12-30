//! A size across a view without a diameter sign: a diameter where the drawing shows a round part, a question where it shows too
//! little, a length on a flat part (#301). Many more sheets: tests/round-or-flat. Original code.

mod common;

use common::drawn::{length, one, others_are_sure, read, round};
use common::{text, with};
use pdf2sc_reader::Refusal;
use pdf2sc_reader::sizes::{Doubt, Kind, Size, Sizes};

/// The four edges of a view whose dimension stands above it.
fn block(x: f64, y: f64, wide: f64, high: f64) -> String {
    format!("{x} {y} {wide} {high} re S\n")
}

/// A centre line in long and short pieces, over both ends of a view.
fn centre(x: f64, from: f64, to: f64) -> String {
    format!("[12 3 3 3] 0 d {x} {from} m {x} {to} l S [] 0 d\n")
}

/// A view that is 60 wide, with its size above it, and more.
fn view(more: &str) -> Sizes {
    let all = read(&(length("30", 100.0, 240.0, 60.0) + &block(100.0, 110.0, 60.0, 100.0) + more));
    others_are_sure(&all);
    all
}

fn is_length(size: &Size) {
    assert_eq!(size.kind, Kind::Length);
    assert!(size.sure(), "{:?}", size.doubts);
}

#[test]
fn a_centre_line_and_a_round_as_wide_make_a_diameter() {
    let all = view(&(centre(130.0, 100.0, 220.0) + &round(130.0, 85.0 - 25.0, 30.0)));
    let size = one(&all, "\u{d8}30");
    assert_eq!((size.kind, size.value), (Kind::Diameter, Some(30.0)));
    // No sign stands there: it is marked, as each guess is.
    assert_eq!(size.doubts, [Doubt::LengthOrDiameter]);
    assert!(size.others.is_empty(), "{:?}", size.others);
    assert!(!size.points.is_empty());
    let said = size.told.join(" ");
    assert!(said.contains("a round just as wide"), "{said}");
}

#[test]
fn a_centre_line_alone_is_a_question() {
    let all = view(&centre(130.0, 100.0, 220.0));
    let size = one(&all, "30");
    assert_eq!(size.kind, Kind::Length);
    assert_eq!(size.doubts, [Doubt::LengthOrDiameter]);
    assert_eq!(size.others, ["\u{d8}30"]);
}

#[test]
fn a_flat_part_keeps_its_length() {
    is_length(one(&view(""), "30"));
    // A hole beside the middle is seen from above.
    is_length(one(&view(&round(115.0, 160.0, 5.0)), "30"));
    // The sheet says that it is a plate.
    let plate = centre(130.0, 100.0, 220.0) + &text("PLATE", 300.0, 60.0);
    is_length(one(&view(&plate), "30"));
}

/// A slot in the round view of an end, on its centre line, and a piece in the circle of an enlarged detail.
#[test]
fn a_piece_within_a_round_keeps_its_length() {
    let around = centre(130.0, 80.0, 240.0) + &round(130.0, 160.0, 65.0);
    is_length(one(&view(&around), "30"));
}

/// The end of the part has two flat sides.
#[test]
fn a_square_end_keeps_the_length() {
    let more = centre(130.0, 100.0, 220.0) + &block(100.0, 25.0, 60.0, 60.0);
    is_length(one(&view(&more), "30"));
}

/// A view with so many lines within it.
fn dense(lines: u32) -> String {
    let mut content = length("30", 100.0, 240.0, 60.0) + &block(100.0, 110.0, 60.0, 100.0);
    for i in 0..lines {
        let x = 105.0 + f64::from(i) * 48.0 / f64::from(lines);
        content += &format!("{x:.3} 115 m {x:.3} 205 l S\n");
    }
    content
}

/// Thousands of lines within one view cost no page its sizes. Beyond that the page has a clear refusal, as without this rule.
#[test]
fn a_page_with_many_lines_keeps_its_sizes() {
    is_length(one(&read(&dense(6_000)), "30"));
    let page = with(&dense(8_000)).read().unwrap();
    assert!(matches!(page.sizes(), Err(Refusal::Crowded)));
}
