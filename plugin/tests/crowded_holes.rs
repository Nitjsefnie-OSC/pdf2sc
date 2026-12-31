//! A full sheet asks what a plain one asks (#367): the frame of a sheet can have thousands of marks, and neither a hole in another width
//! of line (#201) nor a line of a size among the edges (#109) is passed over for them.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, L, across, box_of, down, round};
use common::{asked, built, draw, set, size, told};
use pdf2sc_plugin::build::one_width::NOT_LOOKED_FOR;
use pdf2sc_plugin::build::page::MOST;
use serde_json::{Value, json};
use std::f64::consts::TAU;

const HOLES: [[f64; 2]; 4] = [
    [160.0, 160.0],
    [440.0, 160.0],
    [440.0, 280.0],
    [160.0, 280.0],
];

fn circle([x, y]: [f64; 2], r: f64) -> [f64; 5] {
    [x, y, r, 0.0, TAU]
}

/// A plate of 100 x 60 with four holes, whose thickness is typed. `width`: that of the lines of its holes.
fn plate(width: f64) -> Value {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 100.0, 500.0, 340.0));
    d.sizes.extend([
        across(100.0, 100.0, 500.0, 380.0),
        down(60.0, 100.0, 340.0, 60.0),
        across(15.0, 100.0, 160.0, 400.0),
        across(70.0, 160.0, 440.0, 400.0),
        down(15.0, 100.0, 160.0, 30.0),
        down(30.0, 160.0, 280.0, 30.0),
        round("diameter", 10.0, HOLES[0], 20.0, [0.3, 2.4, 4.5]).times(4),
    ]);
    let mut file = d.file();
    let n = size(&mut file, "length", 8.0, &[], None);
    set(&mut file["dimensions"][n], json!({"name": "thickness"}));
    let holes = HOLES.map(|at| circle(at, 20.0));
    draw(&mut file, width, "none", &[], &holes);
    file
}

/// The line of a size, so that the sheet has more than one kind of line.
fn with_thin(mut file: Value) -> Value {
    draw(&mut file, 0.5, "none", &[[100.0, 380.0, 500.0, 380.0]], &[]);
    file
}

/// The same sheet with a frame in this width that has more marks on it than a part has lines.
fn full(file: &Value, width: f64) -> Value {
    let page = &file["drawing"]["page"];
    let [w, h] = ["width", "height"].map(|k| page[k].as_f64().unwrap());
    let by = (w - 20.0) / (MOST + 100) as f64;
    let mark = |i: usize| {
        let x = 10.0 + by * i as f64;
        [x, 10.0, x, 14.0]
    };
    let mut all: Vec<L> = (1..MOST + 100).map(mark).collect();
    all.extend(box_of(10.0, 10.0, w - 10.0, h - 10.0));
    let mut out = file.clone();
    draw(&mut out, width, "none", &all, &[]);
    out
}

/// Large and small: a round of less than 6 points is in no other list of the report.
#[test]
fn a_hole_in_another_width_is_the_same_question_on_a_full_sheet() {
    for r in [12.0, 2.4] {
        let mut plain = with_thin(plate(1.4));
        built(&full(&plain, 1.4), "hole 1 (4 times)");
        draw(&mut plain, 1.0, "none", &[], &[circle([300.0, 220.0], r)]);
        asked(&plain, "a circle without a size");
        assert_eq!(told(&full(&plain, 1.4)), told(&plain), "{r}");
    }
}

/// The holes with their sizes outvote the outline (`around` in drawn_holes.rs), and the outline is found all the same.
#[test]
fn holes_that_are_all_in_another_width_are_built_on_a_full_sheet() {
    let mut file = plate(1.0);
    built(&file, "hole 1 (4 times)");
    built(&full(&file, 1.4), "hole 1 (4 times)");
    draw(&mut file, 1.0, "none", &[], &[circle([300.0, 220.0], 12.0)]);
    asked(&full(&file, 1.4), "a circle without a size");
}

/// With one width for all, the lines of the sizes are looked for among the edges, whatever stands on the frame.
#[test]
fn a_full_frame_in_the_only_width_hides_no_line_of_a_size() {
    let mut file = plate(1.4);
    let lines = [
        [100.0, 340.0, 100.0, 386.0],
        [500.0, 340.0, 500.0, 386.0],
        [100.0, 380.0, 500.0, 380.0],
        [100.0, 100.0, 54.0, 100.0],
        [100.0, 340.0, 54.0, 340.0],
        [60.0, 100.0, 60.0, 340.0],
    ];
    draw(&mut file, 1.4, "none", &lines, &[]);
    built(&file, "hole 1 (4 times)");
    let full = full(&file, 1.4);
    built(&full, "hole 1 (4 times)");
    assert!(!told(&full).contains(NOT_LOOKED_FOR), "{}", told(&full));
}
