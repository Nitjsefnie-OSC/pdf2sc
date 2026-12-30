//! A sheet that is looked at larger for its small sides shows the same lines there (#78): dashes that the file has as single strokes are
//! one hidden line, and the strokes of a round are one round. Both are known by distances on the paper. All sheets are made up.
//! Provenance: original code.

mod common;

use common::draw;
use common::sheet::{Drawing, L, across, box_of, down, round};
use pdf2sc_plugin::build::by_kind::groups;
use pdf2sc_plugin::build::given::Turn;
use pdf2sc_plugin::build::page::Group;
use pdf2sc_plugin::build::small_sides::{shows_the_same, small};
use pdf2sc_plugin::file::{File, read};
use std::f64::consts::FRAC_PI_2;

/// Points: how far the cut corner goes in, both ways.
const CUT: f64 = 0.3;

/// A line in dashes of 5 points and gaps of 3.
fn strokes([x, y, u, v]: L) -> Vec<L> {
    let long = (u - x).hypot(v - y);
    let at = |t: f64| [x + (u - x) * t / long, y + (v - y) * t / long];
    let from = (0..).map(|i| 8.0 * f64::from(i));
    let all = from.take_while(|t| t + 5.0 <= long);
    all.map(|t| [at(t)[0], at(t)[1], at(t + 5.0)[0], at(t + 5.0)[1]])
        .collect()
}

/// A block of 80 x 40 x 30 mm, 3 points for a mm. Its upper front edge is cut off by 0.1 mm, its lower right one is a round of 8 mm that
/// is drawn in 15 strokes, and a hole of 7 mm from above has a floor.
fn block() -> File {
    let (x, y, side, top) = (200.0, 250.0, 500.0, 100.0);
    let mut d = Drawing::new();
    d.solid.extend([
        [x, y + 120.0, x, y],
        [x, y, x + 240.0, y],
        [x + 240.0, y, x + 240.0, y + 96.0],
        [x + 216.0, y + 120.0, x, y + 120.0],
        [x, y + CUT, x + 240.0, y + CUT],
    ]);
    let on = |i: u32| {
        let t = FRAC_PI_2 * f64::from(i) / 15.0;
        [x + 216.0 + 24.0 * t.cos(), y + 96.0 + 24.0 * t.sin()]
    };
    let round_one = (0..15).map(|i| [on(i)[0], on(i)[1], on(i + 1)[0], on(i + 1)[1]]);
    d.solid.extend(round_one);
    d.solid.extend(box_of(x, top, x + 240.0, top + 90.0));
    d.solid
        .push([x, top + 90.0 - CUT, x + 240.0, top + 90.0 - CUT]);
    d.solid.extend([
        [side, y + 120.0, side, y + CUT],
        [side, y + CUT, side + CUT, y],
        [side + CUT, y, side + 90.0, y],
        [side + 90.0, y, side + 90.0, y + 120.0],
        [side + 90.0, y + 120.0, side, y + 120.0],
    ]);
    let (hole, r) = ([x + 60.0, top + 45.0], 10.5);
    d.arcs
        .push([hole[0], hole[1], r, 0.0, std::f64::consts::TAU]);
    d.sizes.extend([
        across(80.0, x, x + 240.0, 400.0),
        down(40.0, y, y + 120.0, 170.0),
        across(30.0, side, side + 90.0, 400.0),
        across(20.0, x, hole[0], 80.0),
        down(15.0, hole[1], top + 90.0, 170.0),
        round("diameter", 7.0, hole, r, [0.3, 2.4, 4.5]),
        round("radius", 8.0, [x + 216.0, y + 96.0], 24.0, [0.3, 0.8, 1.3]),
    ]);
    let mut file = d.file();
    let hidden = [hole[0], side + 45.0].into_iter().flat_map(|at| {
        [
            [at - r, y, at - r, y + 61.0],
            [at + r, y, at + r, y + 61.0],
            [at - r, y + 61.0, at + r, y + 61.0],
        ]
    });
    let single: Vec<L> = hidden.flat_map(strokes).collect();
    draw(&mut file, 0.7, "none", &single, &[]);
    read(file.to_string().as_bytes()).expect("a file")
}

fn kinds(file: &File) -> Vec<Group> {
    groups(&file.drawing, &Turn::new(0.0).expect("straight"))
}

#[test]
fn dashes_and_rounds_in_strokes_are_the_same_on_the_larger_sheet() {
    let file = block();
    let larger = small(&file).and_then(|s| s.larger(&file));
    let larger = larger.expect("a small side, and all views show the same");
    let by = larger.drawing.page.width / file.drawing.page.width;
    assert!(by > 5.0, "{by}");
    let (one, other) = (kinds(&file), kinds(&larger));
    assert_eq!(one.iter().filter(|g| g.dash).count(), 1);
    for (a, b) in one.iter().zip(&other) {
        assert_eq!((a.dash, a.lines.len()), (b.dash, b.lines.len()));
        let radii = |g: &Group, by: f64| -> Vec<f64> {
            g.arcs
                .iter()
                .map(|c| (c.radius * by * 1e6).round())
                .collect()
        };
        assert_eq!(radii(a, by), radii(b, 1.0));
    }
    // The hole, and the round in one piece.
    assert_eq!(other.iter().map(|g| g.arcs.len()).sum::<usize>(), 2);
}

/// The second guard: when the lines are put together by their distances on the larger page, the hidden ones are gone and the round has
/// corners, and such a sheet is not used.
#[test]
fn a_larger_sheet_with_other_lines_is_not_used() {
    let file = block();
    let mut larger = small(&file).and_then(|s| s.larger(&file)).expect("a sheet");
    let by = larger.drawing.page.width / file.drawing.page.width;
    assert!(shows_the_same(&file, &larger, by));
    larger.drawing.larger = None;
    assert!(!shows_the_same(&file, &larger, by));
}
