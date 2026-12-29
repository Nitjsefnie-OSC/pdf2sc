//! A line right across a face that another view shows going straight on there (#201): it is left out and named, and a step is not.
//! All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down};
use common::{after, told};

const X: f64 = 100.0;
const Y: f64 = 150.0;
const RIGHT: f64 = X + 240.0;
const LOW: f64 = Y + 120.0;
/// Where the line is.
const AT: f64 = X + 90.0;

/// A block of 80 x 40 x 30 mm from the front, from the right and from above, 3 points for a mm. `line`: from the front; `near`: the
/// edge at the front in the view from above.
fn block(line: [f64; 4], near: &[[f64; 4]]) -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(X, Y, RIGHT, LOW));
    d.solid.push(line);
    d.solid.extend(box_of(440.0, Y, 530.0, LOW));
    d.solid.extend([
        [X, 30.0, RIGHT, 30.0],
        [X, 30.0, X, 120.0],
        [RIGHT, 30.0, RIGHT, near[near.len() - 1][3]],
    ]);
    d.solid.extend(near);
    d.sizes.extend([
        across(80.0, X, RIGHT, 300.0),
        down(40.0, Y, LOW, 60.0),
        across(30.0, 440.0, 530.0, 300.0),
        across(30.0, X, AT, 320.0),
    ]);
    d
}

const WHOLE: [f64; 4] = [AT, Y, AT, LOW];
const IN_TWO: [[f64; 4]; 2] = [[X, 120.0, AT, 120.0], [AT, 120.0, RIGHT, 120.0]];
const TOLD: &str = "one line right across it only divides a flat face";

#[test]
fn a_line_where_the_edge_goes_straight_on_is_left_out_and_named() {
    let text = told(&block(WHOLE, &IN_TWO).file());
    assert!(text.starts_with("Will be built: "), "{text}");
    assert!(after(&text, "Assumed: ").contains(TOLD), "{text}");
}

#[test]
fn a_line_that_is_or_can_be_an_edge_stays() {
    // The other view has one edge there, and no place where it is divided.
    let one = [[X, 120.0, RIGHT, 120.0]];
    // Only over a part of the height.
    let short = [AT, Y, AT, LOW - 30.0];
    // A step of 5 mm.
    let step = [
        [X, 120.0, AT, 120.0],
        [AT, 120.0, AT, 105.0],
        [AT, 105.0, RIGHT, 105.0],
    ];
    // The nearer edge has a groove there.
    let groove = [
        IN_TWO[0],
        [AT, 120.0, AT + 9.0, 110.0],
        [AT + 9.0, 110.0, RIGHT, 110.0],
    ];
    for (n, d) in [
        block(WHOLE, &one),
        block(short, &IN_TWO),
        block(WHOLE, &step),
        block(WHOLE, &groove),
    ]
    .iter()
    .enumerate()
    {
        let text = told(&d.file());
        assert!(!text.contains(TOLD), "{n}: {text}");
    }
    // The step is built as one.
    let mut d = block(WHOLE, &step);
    d.sizes.push(down(5.0, 105.0, 120.0, 370.0));
    let text = told(&d.file());
    assert!(!text.contains(TOLD), "{text}");
}
