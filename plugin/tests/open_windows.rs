//! A window that only its own view shows, on a sheet without hidden lines, goes through and says so (#201); and each thing that
//! speaks against it leaves a question. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down};
use common::{after, asked, built, told};
use pdf2sc_plugin::build::unseen::ONLY_END;
use pdf2sc_plugin::build::windows::NOT_THROUGH;

const X: f64 = 100.0;
const Y: f64 = 150.0;
const RIGHT: f64 = 440.0;

/// A plate of 80 x 40 x 10 mm from the front and from the right, 3 points for a mm, with a window of 20 x 12 mm. No line is hidden.
fn plate() -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(X, Y, X + 240.0, Y + 120.0));
    d.solid
        .extend(box_of(X + 120.0, Y + 42.0, X + 180.0, Y + 78.0));
    d.solid.extend(box_of(RIGHT, Y, RIGHT + 30.0, Y + 120.0));
    d.sizes.extend([
        across(80.0, X, X + 240.0, 300.0),
        down(40.0, Y, Y + 120.0, 60.0),
        across(10.0, RIGHT, RIGHT + 30.0, 300.0),
        across(40.0, X, X + 120.0, 120.0),
        across(20.0, X + 120.0, X + 180.0, 120.0),
        down(14.0, Y, Y + 42.0, 80.0),
        down(12.0, Y + 42.0, Y + 78.0, 80.0),
    ]);
    d
}

#[test]
fn it_goes_through_and_the_part_says_that_nobody_said_so() {
    let text = told(&plate().file());
    assert!(text.starts_with("Will be built: "), "{text}");
    let says = after(&text, "Assumed: ");
    assert!(says.contains("the window at "), "{text}");
    assert!(says.contains(ONLY_END), "{text}");
}

#[test]
fn a_sheet_with_hidden_lines_that_go_through_says_it_itself() {
    let mut d = plate();
    let walls = [42.0, 78.0].map(|at| [RIGHT, Y + at, RIGHT + 30.0, Y + at]);
    d.dashed.extend(walls);
    built(&d.file(), "window");
    assert!(!told(&d.file()).contains(ONLY_END));
}

#[test]
fn what_speaks_against_it_leaves_a_question() {
    // A hidden line anywhere: then those of the window are missing.
    let mut hidden = plate();
    hidden
        .dashed
        .push([X + 20.0, Y + 100.0, X + 60.0, Y + 100.0]);
    // Its floor, seen in the view from the right, and one wall that ends there.
    let mut floor = plate();
    let at = RIGHT + 15.0;
    floor.solid.push([at, Y + 42.0, at, Y + 78.0]);
    let mut wall = plate();
    wall.solid.push([at, Y + 42.0, RIGHT + 30.0, Y + 42.0]);
    for (n, d) in [hidden, floor, wall].iter().enumerate() {
        let text = told(&d.file());
        assert!(
            text.starts_with("The part cannot be built: "),
            "{n}: {text}"
        );
    }
    // The other face, without the window.
    let mut behind = plate();
    behind.solid.extend(box_of(540.0, Y, 780.0, Y + 120.0));
    asked(&behind.file(), NOT_THROUGH);
    // A word about a depth.
    let mut word = plate();
    word.notes.push(("POCKET 4 DEEP", "other", [300.0, 420.0]));
    asked(&word.file(), "on the drawing stands \"POCKET 4 DEEP\"");
}
