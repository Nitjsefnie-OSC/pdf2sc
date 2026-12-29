//! Holes that the sheet draws in another width of line than the outline, a corner and a hole of one radius, and the two axes
//! of a sheet (#201).
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, round};
use common::{asked, built, draw, set, size, told};
use serde_json::{Value, json};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

type Circle = [f64; 5];

const AT: [f64; 3] = [0.3, 2.4, 4.5];
const HOLES: [[f64; 2]; 4] = [
    [160.0, 160.0],
    [440.0, 160.0],
    [440.0, 280.0],
    [160.0, 280.0],
];
const OTHER: &str = "in another width than its edges";

fn circle([x, y]: [f64; 2], r: f64) -> Circle {
    [x, y, r, 0.0, TAU]
}

/// A plate of 100 x 60, 4 points for a mm, with the places of four holes of 10.
fn plate() -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 100.0, 500.0, 340.0));
    d.sizes.extend([
        across(100.0, 100.0, 500.0, 380.0),
        down(60.0, 100.0, 340.0, 60.0),
        across(15.0, 100.0, 160.0, 400.0),
        across(70.0, 160.0, 440.0, 400.0),
        down(15.0, 100.0, 160.0, 30.0),
        down(30.0, 160.0, 280.0, 30.0),
        round("diameter", 10.0, HOLES[0], 20.0, AT).times(4),
    ]);
    d
}

fn thick(d: &Drawing) -> Value {
    let mut file = d.file();
    let n = size(&mut file, "length", 8.0, &[], None);
    set(&mut file["dimensions"][n], json!({"name": "thickness"}));
    file
}

fn with(d: &Drawing, width: f64, circles: &[Circle]) -> Value {
    let mut file = thick(d);
    draw(&mut file, width, "none", &[], circles);
    file
}

#[test]
fn circles_in_a_somewhat_thinner_line_are_holes() {
    let holes = HOLES.map(|at| circle(at, 20.0));
    for width in [1.0, 2.0] {
        let file = with(&plate(), width, &holes);
        built(&file, "hole 1 (4 times)");
        assert!(!told(&file).contains(OTHER), "{}", told(&file));
        // The leader of a size is no reason to leave its hole out.
        let mut led = file.clone();
        draw(&mut led, 0.5, "none", &[[180.0, 160.0, 250.0, 200.0]], &[]);
        built(&led, "hole 1 (4 times)");
        // One more without a size is asked for, not left out.
        let more = [&holes[..], &[circle([300.0, 220.0], 12.0)]].concat();
        asked(&with(&plate(), width, &more), "a circle without a size");
    }
}

/// Their middles, the round of a thread and what is not in the part are no holes, and neither is what has a leader.
#[test]
fn other_circles_in_that_line_are_only_named() {
    let mut d = plate();
    d.arcs.extend(HOLES.map(|at| circle(at, 20.0)));
    let through = circle([300.0, 220.0], 140.0_f64.hypot(60.0));
    for other in [through, circle(HOLES[1], 26.0), circle([300.0, 100.0], 9.0)] {
        built(&with(&d, 1.0, &[other]), OTHER);
    }
    // Thin, as the lines of the sizes are.
    built(&with(&d, 0.5, &[circle([300.0, 220.0], 12.0)]), OTHER);
    // Around a detail, here the corner of a pocket: the pocket is the question, and not the circle.
    let mut pocket = d.clone();
    pocket.solid.extend(box_of(250.0, 180.0, 350.0, 260.0));
    let text = told(&with(&pocket, 1.0, &[circle([250.0, 180.0], 12.0)]));
    assert!(text.starts_with("The part cannot be built: "), "{text}");
    assert!(!text.contains("a circle without a size"), "{text}");
    // The number of a piece in its circle, with a leader.
    let mut file = with(&d, 1.0, &[circle([300.0, 220.0], 12.0)]);
    let leader = [[312.0, 220.0, 380.0, 220.0]];
    draw(&mut file, 0.5, "none", &leader, &[]);
    built(&file, OTHER);
}

/// The same plate with round corners as large as its holes. `sizes`: how many times the radius is said.
fn rounded(corners: u32) -> Drawing {
    let mut d = plate();
    d.solid = vec![
        [120.0, 100.0, 480.0, 100.0],
        [500.0, 120.0, 500.0, 320.0],
        [480.0, 340.0, 120.0, 340.0],
        [100.0, 320.0, 100.0, 120.0],
    ];
    d.arcs = vec![
        [120.0, 120.0, 20.0, PI, FRAC_PI_2],
        [480.0, 120.0, 20.0, -FRAC_PI_2, FRAC_PI_2],
        [480.0, 320.0, 20.0, 0.0, FRAC_PI_2],
        [120.0, 320.0, 20.0, FRAC_PI_2, FRAC_PI_2],
    ];
    d.arcs.extend(HOLES.map(|at| circle(at, 20.0)));
    let at = [PI + 0.2, PI + 0.7, PI + 1.2];
    d.thin = vec![[100.0, 380.0, 500.0, 380.0]];
    let radius = round("radius", 5.0, [120.0, 120.0], 20.0, at);
    d.sizes.push(radius.times(corners));
    d
}

#[test]
fn a_corner_and_a_hole_of_one_radius_are_counted_each_for_itself() {
    built(&thick(&rounded(4)), "hole 1 (4 times)");
    // Without a count the corners are the question, and not the holes.
    let why = told(&thick(&rounded(1)));
    assert!(
        why.contains("a size at one of several equal rounds"),
        "{why}"
    );
    assert!(why.contains("4 equal rounds"), "{why}");
    // Without a size of their own the corners do not take the one of the holes.
    let mut d = rounded(4);
    d.sizes.pop();
    let text = told(&thick(&d));
    assert!(text.starts_with("The part cannot be built: "), "{text}");
    assert!(!text.contains("counts more or fewer"), "{text}");
    // A count that is for both together is wrong for each of them.
    let mut d = rounded(4);
    d.sizes[6].count = 3;
    let text = told(&thick(&d));
    assert!(text.starts_with("The part cannot be built: "), "{text}");
}

#[test]
fn the_two_axes_of_a_sheet_are_passed_over_and_named() {
    let level = [80.0, 180.0, 520.0, 180.0];
    let upright = [260.0, 80.0, 260.0, 360.0];
    let mut d = plate();
    d.arcs.extend(HOLES.map(|at| circle(at, 20.0)));
    d.chain = vec![level, upright];
    built(
        &thick(&d),
        "the two middle lines across the whole of the front view",
    );
    // One alone can be that of a hole that the builder does not see, and so can one that ends inside.
    for chain in [
        vec![level],
        vec![upright],
        vec![level, [260.0, 80.0, 260.0, 240.0]],
        vec![level, upright, [350.0, 80.0, 350.0, 240.0]],
    ] {
        d.chain = chain;
        asked(&thick(&d), "a middle line where no round is");
    }
}
