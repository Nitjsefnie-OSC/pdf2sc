//! An angle on a part that is built from lengths and rounds: what the other sizes say already is checked, and anything else is a
//! question (#148).
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, L, Said, across, box_of, down, pin, round};
use common::{asked, built, draw, lines_of, set, size, told};
use serde_json::{Value, json};
use std::f64::consts::TAU;

/// Marks from the upper end of a bevel so high to the right, or to the left, and along it.
fn marks(high: f64, side: f64) -> [[f64; 2]; 3] {
    [[420.0, 100.0], [side, 100.0], [440.0, 100.0 + high]]
}

const OUTSIDE: f64 = 460.0;
const INSIDE: f64 = 380.0;

fn angle(value: f64, points: [[f64; 2]; 3]) -> Said {
    Said {
        kind: "angle",
        points: points.to_vec(),
        ..across(value, 0.0, 0.0, 0.0)
    }
}

/// A plate of 100 x 60 with a hole of 10, 4 points for a mm. Its upper right corner is cut off, 20 to the left and `high` down.
fn bevel(high: f64, angle: Option<Said>) -> Drawing {
    let end = 100.0 + 4.0 * high;
    let mut d = Drawing::new();
    d.solid = lines_of(&[
        [100.0, 100.0],
        [420.0, 100.0],
        [500.0, end],
        [500.0, 340.0],
        [100.0, 340.0],
    ]);
    d.arcs.push([200.0, 220.0, 20.0, 0.0, TAU]);
    d.chain.push([174.0, 220.0, 226.0, 220.0]);
    d.sizes.extend([
        across(100.0, 100.0, 500.0, 380.0),
        down(60.0, 100.0, 340.0, 60.0),
        round("diameter", 10.0, [200.0, 220.0], 20.0, [0.3, 2.4, 4.5]),
        across(25.0, 100.0, 200.0, 80.0),
        down(30.0, 100.0, 220.0, 540.0),
        across(20.0, 420.0, 500.0, 70.0),
        down(high, 100.0, end, 520.0),
    ]);
    d.sizes.extend(angle);
    d
}

/// As the only view, with a thickness that somebody typed.
fn plate(high: f64, angle: Option<Said>) -> Value {
    let mut file = bevel(high, angle).file();
    let n = size(&mut file, "length", 8.0, &[], None);
    set(&mut file["dimensions"][n], json!({"name": "thickness"}));
    file
}

/// With the view from the right, which shows the lower edge of the bevel.
fn two_views(high: f64, angle: Option<Said>) -> Value {
    let mut d = bevel(high, angle);
    let edge: L = [560.0, 100.0 + 4.0 * high, 592.0, 100.0 + 4.0 * high];
    d.solid.extend(box_of(560.0, 100.0, 592.0, 340.0));
    d.solid.push(edge);
    d.sizes.push(across(8.0, 560.0, 592.0, 380.0));
    d.sizes[2].words = Some("THRU");
    d.file()
}

#[test]
fn an_angle_that_the_lengths_give_too_is_checked_and_left_out() {
    let upright = [[500.0, 180.0], [440.0, 120.0], [500.0, 140.0]];
    for file in [plate, two_views] {
        built(&file(20.0, None), "from the outline of the front view");
        for (high, value, marks) in [
            (20.0, 45.0, marks(20.0, OUTSIDE)),
            (20.0, 135.0, marks(20.0, INSIDE)),
            (20.0, 45.0, upright),
            (15.0, 36.87, marks(15.0, OUTSIDE)),
            (15.0, 37.0, marks(15.0, OUTSIDE)),
            (15.0, 143.0, marks(15.0, INSIDE)),
        ] {
            built(
                &file(high, Some(angle(value, marks))),
                "that follows from the other sizes, and the part does not go by it",
            );
        }
    }
}

#[test]
fn an_angle_that_says_something_else_is_a_question() {
    for file in [plate, two_views] {
        for (high, value) in [(20.0, 47.0), (20.0, 60.0), (15.0, 45.0), (15.0, 38.0)] {
            let file = file(high, Some(angle(value, marks(high, OUTSIDE))));
            asked(&file, "degrees off from what the others say");
        }
    }
}

/// The lines that are drawn for the angle are no edges.
#[test]
fn the_lines_of_the_angle_are_known() {
    let mut file = plate(20.0, Some(angle(45.0, marks(20.0, OUTSIDE))));
    let arc = [420.0, 100.0, 40.0, 0.0, TAU / 8.0];
    draw(
        &mut file,
        0.5,
        "none",
        &[[424.0, 100.0, 470.0, 100.0]],
        &[arc],
    );
    built(&file, "that follows from the other sizes");
    assert!(!told(&file).contains("another width"), "{}", told(&file));
}

/// The builder goes by lengths: when only the angle gives a place, the person has to know that it does not count.
#[test]
fn an_angle_gives_no_place() {
    let mut d = bevel(20.0, Some(angle(45.0, marks(20.0, OUTSIDE))));
    d.sizes.remove(6);
    let mut file = d.file();
    let n = size(&mut file, "length", 8.0, &[], None);
    set(&mut file["dimensions"][n], json!({"name": "thickness"}));
    asked(&file, "a place without a size");
    asked(&file, "no place goes by an angle (");
}

#[test]
fn an_angle_that_cannot_be_compared_is_a_question() {
    let nowhere = [[300.0, 200.0], [340.0, 200.0], [320.0, 220.0]];
    asked(&plate(20.0, Some(angle(45.0, nowhere))), "an angle (");
    // The builder of turned parts knows no slopes by their angle.
    let mut turned = pin(None);
    turned.sizes.push(angle(
        45.0,
        [[214.0, 165.0], [219.0, 165.0], [217.0, 168.0]],
    ));
    asked(&turned.file(), "an angle (");
}

#[test]
fn only_one_of_equal_angles_is_compared() {
    let twice = angle(45.0, marks(20.0, OUTSIDE)).times(2);
    built(&plate(20.0, Some(twice)), "is there 2 times: only the one");
}
