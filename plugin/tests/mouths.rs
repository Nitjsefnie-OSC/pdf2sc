//! A block with a seat for a screw (#201): a chamfer around the mouth of its hole is one edge, though the section shows two; the hole
//! goes on from the floor of the counterbore; a diameter can be measured beside its circle. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, L, across, box_of, down, round};
use common::{asked, built};
use std::f64::consts::TAU;

const ALL: [f64; 3] = [0.3, 2.4, 4.5];
/// The left side of both views, the top of the view from above, and the top and the bottom of the section.
const X: f64 = 100.0;
const Y: f64 = 60.0;
const TOP: f64 = 240.0;
const LOW: f64 = 300.0;

/// 60 x 40 x 20 mm, 3 points for a mm, seen from above and as a section.
fn block() -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(X, Y, X + 180.0, Y + 120.0));
    d.solid.extend(box_of(X, TOP, X + 180.0, LOW));
    let hatch = |i: f64| [X + 6.0 * i, LOW - 2.0, X + 6.0 * i + 8.0, LOW - 10.0];
    d.thin.extend((1..6).map(|i| hatch(f64::from(i))));
    d.sizes.extend([
        across(60.0, X, X + 180.0, 340.0),
        down(20.0, TOP, LOW, 60.0),
        down(40.0, Y, Y + 120.0, 60.0),
        down(20.0, Y, Y + 60.0, 80.0),
        down(8.0, TOP, TOP + 24.0, 320.0),
    ]);
    d
}

/// A hole of 10 mm at x, and one of 20 mm around it, 8 mm deep, with a chamfer of 1 mm at its mouth.
fn seat(d: &mut Drawing, x: f64) {
    let (floor, end) = (TOP + 24.0, TOP + 3.0);
    let half: [L; 3] = [
        [15.0, LOW, 15.0, floor],
        [30.0, floor, 30.0, end],
        [30.0, end, 33.0, TOP],
    ];
    for side in [-1.0, 1.0] {
        d.solid
            .extend(half.map(|l| [x + side * l[0], l[1], x + side * l[2], l[3]]));
    }
    d.solid.push([x - 30.0, floor, x + 30.0, floor]);
    d.solid.push([x - 30.0, end, x + 30.0, end]);
    d.arcs
        .extend([15.0, 30.0, 33.0].map(|r| [x, Y + 60.0, r, 0.0, TAU]));
}

/// One seat, 25 mm from the left. Sizes 5 and 6 are its diameters.
fn one(note: Option<&'static str>) -> Drawing {
    let mut d = block();
    seat(&mut d, 175.0);
    d.sizes.push(across(25.0, X, 175.0, 40.0));
    for (value, r) in [(10.0, 15.0), (20.0, 30.0)] {
        d.sizes
            .push(round("diameter", value, [175.0, Y + 60.0], r, ALL));
    }
    d.notes
        .extend(note.map(|text| (text, "other", [206.0, TOP + 1.0])));
    d
}

const NOTE: Option<&str> = Some("1 X 45°");

#[test]
fn one_note_is_for_the_two_edges_of_one_mouth() {
    let file = one(NOTE).file();
    built(&file, "chamfer 1 of a hole: ");
    built(&file, "around the mouth of the one hole");
    // No word says that the hole goes through. Its walls end at the floor of the wider one, whose walls go on.
    built(&file, "shows its walls from face to face");
}

#[test]
fn how_many_there_are_is_what_the_view_of_the_holes_shows() {
    asked(&one(Some("2X 1 X 45°")).file(), "and the views show 1");
    let two = |note| {
        let mut d = block();
        for x in [160.0, 235.0] {
            seat(&mut d, x);
        }
        d.sizes.push(across(20.0, X, 160.0, 40.0));
        d.sizes.push(across(25.0, 160.0, 235.0, 40.0));
        for (value, r) in [(10.0, 15.0), (20.0, 30.0)] {
            let size = round("diameter", value, [160.0, Y + 60.0], r, ALL);
            d.sizes.push(size.times(2));
        }
        d.notes.push((note, "other", [191.0, TOP + 1.0]));
        d.file()
    };
    built(&two("2X 1 X 45°"), "around the mouths of the 2 holes");
    built(&two("1 X 45° TYP"), "chamfer 2 of a hole: ");
    asked(&two("1 X 45°"), "and the views show 2");
}

#[test]
fn a_mouth_that_the_views_do_not_both_show_is_a_question() {
    asked(&one(None).file(), "circle");
    // No second circle around the hole: two slanted edges are two.
    let mut d = one(NOTE);
    d.arcs.pop();
    asked(&d.file(), "and the views show 2");
    // Another circle than the slanted edges end at.
    let mut d = one(NOTE);
    d.arcs[2][2] = 36.0;
    asked(&d.file(), "and the views show 2");
    // No edge at the end of the walls.
    let mut d = one(NOTE);
    d.solid.pop();
    asked(&d.file(), "and the views show 2");
}

#[test]
fn a_chamfer_at_each_end_of_a_hole_is_no_pair_at_one() {
    let mut d = block();
    let x = 175.0;
    for side in [-1.0, 1.0] {
        d.solid.extend([
            [x + side * 15.0, LOW - 3.0, x + side * 15.0, TOP + 3.0],
            [x + side * 15.0, TOP + 3.0, x + side * 18.0, TOP],
            [x + side * 15.0, LOW - 3.0, x + side * 18.0, LOW],
        ]);
    }
    for y in [TOP + 3.0, LOW - 3.0] {
        d.solid.push([x - 15.0, y, x + 15.0, y]);
    }
    d.arcs
        .extend([15.0, 18.0].map(|r| [x, Y + 60.0, r, 0.0, TAU]));
    d.sizes[4] = across(25.0, X, x, 40.0);
    let hole = round("diameter", 10.0, [x, Y + 60.0], 15.0, ALL);
    d.sizes.push(hole.words("THRU"));
    d.notes.push(("1 X 45°", "other", [192.0, TOP + 1.0]));
    asked(&d.file(), "and the views show 4");
}

/// The marks of a diameter whose dimension line stands at this height, away from its circle.
fn beside(d: &mut Drawing, size: usize, r: f64, y: f64) {
    d.sizes[size].points = round("diameter", 1.0, [175.0, y], r, ALL).points;
}

#[test]
fn a_diameter_beside_its_circle_belongs_to_it() {
    let mut d = one(NOTE);
    beside(&mut d, 6, 15.0, 205.0);
    // Nothing leads from it to the circle, and it stands at the walls of the hole in the section.
    built(&d.file(), "a plate of");
    let mut led = one(NOTE);
    led.solid.retain(|l| !(l[0] == l[2] && l[1] == LOW));
    beside(&mut led, 6, 15.0, 205.0);
    asked(&led.file(), "");
    // Two extension lines lead to it in a sheet whose section says nothing about it.
    let mut plain = Drawing::new();
    plain.solid.extend(box_of(X, Y, X + 180.0, Y + 120.0));
    plain.solid.extend(box_of(X, TOP, X + 180.0, LOW));
    plain.solid.extend(box_of(340.0, TOP, 460.0, LOW));
    plain.arcs.push([175.0, Y + 60.0, 15.0, 0.0, TAU]);
    plain.sizes.extend(block().sizes[..4].to_vec());
    plain.sizes.push(across(25.0, X, 175.0, 40.0));
    let hole = round("diameter", 10.0, [175.0, 205.0], 15.0, ALL);
    plain.sizes.push(hole.words("THRU"));
    asked(&plain.file(), "circle");
    let lead = [160.0, 190.0].map(|x| [x, Y + 62.0, x, 209.0]);
    plain.thin.extend(lead);
    built(&plain.file(), "hole 1: ");
    // One that leads elsewhere is none.
    plain.thin[0][1] = Y + 80.0;
    asked(&plain.file(), "circle");
}

#[test]
fn a_hole_that_stops_before_the_wider_one_is_a_question() {
    let mut d = one(NOTE);
    for l in d.solid.iter_mut().filter(|l| l[0] == l[2] && l[1] == LOW) {
        l[3] += 12.0;
    }
    asked(&d.file(), "");
}
