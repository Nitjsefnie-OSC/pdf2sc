//! A circle with a number or a sign in it that stands inside of a view (#366): it can be a hole, so it never goes in silence. The plate
//! is the made-up one of `color_tests`, with a length of 50 inside of its front view. Original code.

use crate::both_tests::common::{
    drawn::{round, strokes},
    text,
};
use crate::color_tests::{VOLUME, alone_with, built};
use crate::tests::{MODEL, StandIn};
use crate::tried::{Answers, Doubt};
use crate::{Opened, Want, open};
use serde_json::Value;

const BLACK: &str = "0 0 0 RG 0 0 0 rg ";

/// `more` is drawn in black, as the edges are.
pub fn plate_sheet(more: &str) -> Vec<u8> {
    alone_with("0.6 0 0", 270.0, &format!("{BLACK}{more}"))
}

/// The design and the report, with SolidCraft making the plate with its one hole of 20.
fn opened(more: &str, doubt: Doubt) -> (Value, Value) {
    let plain = built(plate_sheet("")).expect("a part");
    let volume = plain.solid.volume();
    assert!((volume / VOLUME - 1.0).abs() < 1e-3, "{volume}");
    let mut host = StandIn::new(&plain.solid);
    let answers = Answers {
        doubt,
        ..MODEL.answers
    };
    let want = Want { answers, ..MODEL };
    let Opened { design, report } =
        open(plate_sheet(more), "x.pdf", want, &mut host).expect("opened");
    (serde_json::from_str(&design).expect("a design"), report)
}

fn is_part(report: &Value) -> bool {
    let summary = report["summary"].as_str().unwrap_or_default();
    summary.contains("The part is built") || summary.contains("Built")
}

/// Each row of the report.
fn rows(report: &Value) -> Vec<&str> {
    let items = report["items"].as_array().expect("rows").iter();
    items.filter_map(|i| i["title"].as_str()).collect()
}

/// With "Build it" the name says `CHECK:` and a row says what was left out and where; with "Stop and tell me" there is no part.
fn never_in_silence(more: &str, row: &str) {
    let (design, report) = opened(more, Doubt::Build);
    assert!(is_part(&report), "{report:#}");
    assert_eq!(design["name"], "CHECK: x", "{report:#}");
    assert!(rows(&report).contains(&row), "{row}: {report:#}");
    let (_, report) = opened(more, Doubt::Stop);
    assert!(!is_part(&report), "{report:#}");
    assert!(report.to_string().contains("can be a hole"), "{report:#}");
}

pub fn numbered(number: &str, x: f64, y: f64, r: f64) -> String {
    round(x, y, r) + &text(number, x - 2.78 * number.len() as f64, y - 3.5)
}

/// A short centre mark that stays inside of its circle.
fn marked(x: f64, y: f64, r: f64) -> String {
    let (w, e, s, n) = (x - 6.0, x + 6.0, y - 6.0, y + 6.0);
    round(x, y, r) + &format!("{w} {y} m {e} {y} l S {x} {s} m {x} {n} l S\n")
}

#[test]
fn the_plate_with_a_size_inside_is_sure() {
    let (design, report) = opened("", Doubt::Build);
    assert!(is_part(&report), "{report:#}");
    assert_eq!(design["name"], "", "{report:#}");
}

/// The number is that of a hole, or its size. Or an inspector put it beside the 50: nobody can see which.
#[test]
fn a_circle_with_a_number_in_a_view_is_named() {
    for (number, r) in [("6", 5.8), ("7", 7.0), ("12", 8.0)] {
        let more = numbered(number, 261.0 - r, 200.0, r);
        never_in_silence(
            &more,
            &format!("The circle with {number} in view 1: is it a hole?"),
        );
    }
}

/// The marks are as long as each other, so they are no digits, and each circle keeps its question.
#[test]
fn three_holes_of_different_size_with_short_centre_marks_are_asked_about() {
    let holes = [
        (253.0, 200.0, 7.5),
        (287.0, 200.0, 8.5),
        (253.0, 219.0, 9.3),
    ];
    let more = holes.map(|(x, y, r)| marked(x, y, r)).concat();
    for doubt in [Doubt::Build, Doubt::Stop] {
        let (_, report) = opened(&more, doubt);
        assert!(!is_part(&report), "{report:#}");
        let row = "No part: the size of one circle was not found.";
        assert!(rows(&report).contains(&row), "{report:#}");
    }
}

/// Three different signs, which can be digits or the marks of three holes.
#[test]
fn circles_with_drawn_signs_in_a_view_are_named() {
    let at = [
        ("3", 253.0, 200.0),
        ("4", 287.0, 200.0),
        ("2", 253.0, 219.0),
    ];
    let one = |(n, x, y): (&str, f64, f64)| round(x, y, 6.5) + &strokes(n, x - 2.0, y - 4.0);
    never_in_silence(
        &at.map(one).concat(),
        "3 circles with signs in view 1: is one a hole?",
    );
}

/// Four equal holes, each with its number.
#[test]
fn a_pattern_of_holes_with_numbers_is_named() {
    let at = [
        ("1", 254.0, 190.0),
        ("2", 254.0, 210.0),
        ("3", 286.0, 190.0),
        ("4", 286.0, 210.0),
    ];
    let more = at.map(|(n, x, y)| numbered(n, x, y, 6.0)).concat();
    never_in_silence(&more, "4 circles with numbers in view 1: is one a hole?");
}

/// Lines that do not close are taken for no view, but they can be a view with a gap in it. With "Stop and tell me" that is asked first.
#[test]
fn a_circle_in_an_outline_that_does_not_close_is_named() {
    let open = "490 100 m 435 100 l 435 140 l 490 140 l S\n";
    let more = format!("{open}{}", numbered("7", 470.0, 120.0, 5.8));
    for (doubt, part) in [(Doubt::Build, true), (Doubt::Stop, false)] {
        let (design, report) = opened(&more, doubt);
        assert_eq!(is_part(&report), part, "{report:#}");
        assert!(!part || design["name"] == "CHECK: x", "{report:#}");
        let row = "The circle with 7 in view 3: is it a hole?";
        assert!(rows(&report).contains(&row), "{report:#}");
    }
}

/// A part of a view, with its lower left corner here: two edges, and a thin break line at each end. The circle with 7 is in its middle,
/// and circles with 8 and 9 are beside the 100 and the upper 50 of the plate.
pub fn broken_off(x: f64, y: f64) -> String {
    let edges = [y, y + 40.0].map(|y| format!("{x} {y} m {} {y} l S\n", x + 110.0));
    let ends = [x, x + 110.0].map(|x| {
        let [a, b, c, d] = [0.0, 16.0, 24.0, 40.0].map(|n| y + n);
        let (right, left) = (x + 4.0, x - 4.0);
        format!("{x} {a} m {x} {b} l {right} {b} l {left} {c} l {x} {c} l {x} {d} l S\n")
    });
    let circle = numbered("7", x + 55.0, y + 20.0, 5.8)
        + &numbered("8", 200.0, 104.0, 5.8)
        + &numbered("9", 150.0, 305.0, 5.8);
    format!("{}0.1 w {}0.36 w {circle}", edges.concat(), ends.concat())
}

/// Its edges go one way only, so they enclose nothing and are no shape. All sizes are on one side of its upper edge, as of a frame.
#[test]
fn a_circle_in_a_view_that_is_broken_off_is_named() {
    for (x, y) in [(443.0, 300.0), (150.0, 325.0)] {
        let (design, report) = opened(&broken_off(x, y), Doubt::Build);
        assert!(is_part(&report), "{x} {y}: {report:#}");
        assert_eq!(design["name"], "CHECK: x", "{x} {y}: {report:#}");
        let row = "The circle with 7 in no known view: is it a hole?";
        assert!(rows(&report).contains(&row), "{x} {y}: {report:#}");
        // Where it is on the sheet of 600 by 400.
        let [left, below] = [(x + 55.0) / 6.0, (y + 20.0) / 4.0].map(f64::round);
        let place = format!("from the left and from below: 7 at {left} % and {below} %.");
        assert!(report.to_string().contains(&place), "{place}: {report:#}");
    }
}

/// Beside the sizes around the view nothing can be a hole: the part is as sure as without them.
#[test]
fn a_circle_outside_of_the_views_is_no_question() {
    let more = numbered("7", 200.0, 104.0, 5.8) + &numbered("8", 150.0, 305.0, 5.8);
    for doubt in [Doubt::Build, Doubt::Stop] {
        let (design, report) = opened(&more, doubt);
        assert!(is_part(&report), "{report:#}");
        assert_eq!(design["name"], "", "{report:#}");
    }
}

/// Nobody has read signs that are drawn as lines. An M or an L in a circle changes what a size means.
#[test]
fn signs_that_nobody_has_read_are_named() {
    let at = [("3", 200.0, 103.0), ("4", 150.0, 306.0), ("2", 40.0, 178.0)];
    let one = |(n, x, y): (&str, f64, f64)| round(x, y, 6.5) + &strokes(n, x - 2.0, y - 4.0);
    let (design, report) = opened(&at.map(one).concat(), Doubt::Build);
    assert!(is_part(&report), "{report:#}");
    assert_eq!(design["name"], "CHECK: x", "{report:#}");
    let row = "Unread signs at 50, 25, 100: inspection numbers?";
    assert!(rows(&report).contains(&row), "{report:#}");
    // Each of these sizes says so itself, and the 10, which has no sign, does not.
    let params = design["params"].as_array().expect("parameters").iter();
    let asks = params.filter(|p| p["comment"].to_string().contains("A sign in a circle"));
    assert_eq!(asks.count(), 3, "{design:#}");
}
