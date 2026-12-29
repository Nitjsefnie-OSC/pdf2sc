//! Dimension lines with other ends than a filled arrow (#201): a head drawn as an outline, a V beyond the end of the line, a dot.
//! What only looks like one is none. Original code.

mod common;

use common::drawn::{one, others_are_sure, read, round};
use common::text;
use pdf2sc_reader::sizes::{Kind, Sizes};

/// How one end is drawn at x, for a line that comes from the side `way` points away from. Then how far before x the line ends.
type End = fn(f64, f64, f64) -> (String, f64);

/// Three strokes, each its own path, `long` and `wide` points.
fn outline(x: f64, y: f64, way: f64, long: f64, wide: f64) -> String {
    let (foot, a, b) = (x - way * long, y + wide / 2.0, y - wide / 2.0);
    format!("{x} {y} m {foot} {a} l S\n{foot} {a} m {foot} {b} l S\n{foot} {b} m {x} {y} l S\n")
}

fn head(x: f64, y: f64, way: f64) -> (String, f64) {
    (outline(x, y, way, 4.3, 1.8), 4.3)
}

fn small_head(x: f64, y: f64, way: f64) -> (String, f64) {
    (outline(x, y, way, 1.4, 0.5), 1.4)
}

fn beyond(x: f64, y: f64, way: f64) -> (String, f64) {
    let far = x + way * 4.0;
    let leg = |v: f64| format!("{x} {y} m {far} {v} l S\n");
    (leg(y + 1.3) + &leg(y - 1.3), 0.0)
}

/// A filled round of 2.4 points.
fn dot(x: f64, y: f64, _: f64) -> (String, f64) {
    (round(x, y, 1.2).replace("c S\n", "c f\n"), 0.0)
}

/// `cut`: what the ends touch is drawn too.
fn length(number: &str, [x, y, long]: [f64; 3], end: End, cut: bool) -> String {
    let (left, a) = end(x, y, -1.0);
    let (right, b) = end(x + long, y, 1.0);
    let mut out = format!("{} {y} m {} {y} l S\n{left}{right}", x + a, x + long - b);
    if cut {
        for at in [x, x + long] {
            out += &format!("{at} {} m {at} {} l S\n", y - 30.0, y + 4.0);
        }
    }
    out + &text(number, x + long / 2.0 - 5.0, y + 3.0)
}

const ENDS: [(&str, End); 4] = [
    ("an outline", head),
    ("a small outline", small_head),
    ("a V beyond the end", beyond),
    ("a dot", dot),
];

fn is_at_a_line(all: &Sizes, number: &str) -> bool {
    all.sizes
        .iter()
        .any(|s| s.text == number && !s.points.is_empty())
}

#[test]
fn a_length_is_read_with_each_kind_of_end() {
    for (what, end) in ENDS {
        let all = read(&length("70", [60.0, 200.0, 140.0], end, true));
        others_are_sure(&all);
        let size = one(&all, "70");
        assert_eq!((size.kind, size.value), (Kind::Length, Some(70.0)));
        assert!(size.sure(), "{what}: {:?}", size.doubts);
        for x in [60.0, 200.0] {
            let there = size.points.iter().any(|p| (p[0] - x).abs() < 0.1);
            assert!(there, "{what}: {:?}", size.points);
        }
    }
}

/// Two sizes in a row share the dot or the head that stands between them.
#[test]
fn a_chain_with_other_ends_keeps_its_sizes_apart() {
    for (what, end) in ENDS {
        let first = length("30", [60.0, 200.0, 60.0], end, true);
        let all = read(&(first + &length("40", [120.0, 200.0, 80.0], end, true)));
        for (number, from, to) in [("30", 60.0, 120.0), ("40", 120.0, 200.0)] {
            let size = one(&all, number);
            assert!(size.sure(), "{what}: {number} {:?}", size.doubts);
            let mut at: Vec<f64> = size.points.iter().map(|p| p[0].round()).collect();
            at.sort_by(f64::total_cmp);
            assert_eq!(at, [from, to], "{what}: {number}");
        }
    }
}

/// Without a line that it touches, such a shape can be anything: a triangle, a dot on a face, a fork.
#[test]
fn a_shape_that_touches_nothing_is_no_end() {
    for (what, end) in ENDS {
        let all = read(&length("70", [60.0, 200.0, 140.0], end, false));
        assert!(!is_at_a_line(&all, "70"), "{what}: {all:#?}");
        others_are_sure(&all);
    }
}

/// The line runs into the tip and not into the back: a datum triangle on an edge, and no arrow.
#[test]
fn a_triangle_that_stands_on_a_line_is_no_end() {
    let turned: End = |x, y, way| (outline(x - way * 4.3, y, -way, 4.3, 1.8), 4.3);
    let all = read(&length("70", [60.0, 200.0, 140.0], turned, true));
    assert!(!is_at_a_line(&all, "70"), "{all:#?}");
}

/// A hole that is painted black is no dot, however a line ends in its middle.
#[test]
fn a_large_filled_round_is_no_end() {
    let hole: End = |x, y, _| (round(x, y, 6.0).replace("c S\n", "c f\n"), 0.0);
    let all = read(&length("70", [60.0, 200.0, 140.0], hole, true));
    assert!(!is_at_a_line(&all, "70"), "{all:#?}");
}
