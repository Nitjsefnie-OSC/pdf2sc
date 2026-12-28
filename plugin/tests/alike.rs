//! Round corners in a file that rounds its places: their radii are drawn a little apart (#106).
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, Said, across, box_of, down, round};
use common::{asked, built, told};
use serde_json::Value;
use std::f64::consts::{FRAC_PI_2, TAU};

const ALIKE: &str = "rounds that the file draws almost alike";

/// A plate of 80 x 40 x 10, 3 points for a mm, with four round corners. `drawn`: their radii on the page; `more`: the sizes
/// beside those of the plate.
fn corners(drawn: [f64; 4], more: &[Said]) -> Value {
    let (x0, y0, x1, y1, r) = (100.0, 150.0, 340.0, 270.0, 15.0);
    let mut solid = vec![
        [x0 + r, y0, x1 - r, y0],
        [x1, y0 + r, x1, y1 - r],
        [x1 - r, y1, x0 + r, y1],
        [x0, y1 - r, x0, y0 + r],
    ];
    solid.extend(box_of(440.0, y0, 470.0, y1));
    let arcs = AT.iter().zip(drawn).enumerate();
    let arcs = arcs.map(|(i, (c, r))| [c[0], c[1], r, i as f64 * FRAC_PI_2, FRAC_PI_2]);
    let mut sizes = vec![
        across(80.0, x0, x1, 300.0),
        down(40.0, y0, y1, 80.0),
        across(10.0, 440.0, 470.0, 300.0),
    ];
    sizes.extend(more.iter().cloned());
    Drawing {
        solid,
        arcs: arcs.collect(),
        sizes,
        ..Drawing::new()
    }
    .file()
}

/// The middles of the corners, in the order of their arcs.
const AT: [[f64; 2]; 4] = [
    [325.0, 255.0],
    [115.0, 255.0],
    [115.0, 165.0],
    [325.0, 165.0],
];

/// A radius at a corner.
fn radius(mm: f64, corner: usize) -> Said {
    let from = corner as f64 * FRAC_PI_2;
    round(
        "radius",
        mm,
        AT[corner],
        3.0 * mm,
        [0.3, 0.8, 1.4].map(|a| from + a),
    )
}

#[test]
fn corners_that_are_drawn_a_little_apart_are_equal_by_typ_or_a_count() {
    let typ = radius(5.0, 0).words("TYP");
    let exact = corners([15.0; 4], std::slice::from_ref(&typ));
    built(&exact, "a plate of");
    assert!(!told(&exact).contains(ALIKE));
    // Places on a grid of 0.12 points give a quarter of a circle such radii.
    let rough = [15.0, 14.8, 15.15, 15.0];
    for size in [typ.clone(), radius(5.0, 0).times(4), typ.times(4)] {
        built(&corners(rough, &[size]), &format!("holds for 4 {ALIKE}"));
    }
}

#[test]
fn without_a_word_or_with_another_count_they_are_a_question() {
    let rough = [15.0, 14.8, 15.15, 15.0];
    asked(&corners(rough, &[radius(5.0, 0)]), "round");
    asked(&corners(rough, &[radius(5.0, 0).times(3)]), "round");
}

#[test]
fn two_radii_are_never_taken_for_one() {
    // R5 and R5.2 are 0.6 points apart here.
    let other = [15.0, 15.6, 15.0, 15.0];
    for size in [radius(5.0, 0).words("TYP"), radius(5.0, 0).times(4)] {
        asked(&corners(other, &[size]), "round");
    }
    // Nearer to each other, but the second one has its own size.
    let near = [15.0, 15.15, 15.0, 15.0];
    let own = radius(5.05, 1);
    let text = told(&corners(near, &[radius(5.0, 0).times(4), own.clone()]));
    assert!(text.starts_with("The part cannot be built: "), "{text}");
    let text = told(&corners(near, &[radius(5.0, 0).words("TYP"), own]));
    assert!(!text.contains(ALIKE), "{text}");
}

/// A whole circle has a good radius in any file, so nothing is taken for equal there.
#[test]
fn holes_that_are_drawn_apart_stay_apart() {
    let mut file = Drawing::new();
    file.solid = box_of(100.0, 150.0, 340.0, 270.0).to_vec();
    file.solid.extend(box_of(440.0, 150.0, 470.0, 270.0));
    file.arcs = vec![[160.0, 210.0, 9.0, 0.0, TAU], [280.0, 210.0, 9.2, 0.0, TAU]];
    file.sizes = vec![
        across(80.0, 100.0, 340.0, 300.0),
        down(40.0, 150.0, 270.0, 80.0),
        across(10.0, 440.0, 470.0, 300.0),
        across(20.0, 100.0, 160.0, 320.0),
        across(20.0, 280.0, 340.0, 320.0),
        down(20.0, 210.0, 270.0, 60.0),
        round("diameter", 6.0, [160.0, 210.0], 9.0, [0.3, 0.8, 1.4])
            .words("THRU")
            .times(2),
    ];
    asked(&file.file(), "a circle without a size");
}
