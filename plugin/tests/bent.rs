//! A bent strip whose outer round has no size (#108): it follows from the wall and the inside radius, or it is a question.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, round};
use common::{asked, built, told};
use std::f64::consts::FRAC_PI_2;

const TOLD: &str = "has the middle of the round";

/// An L of 40 x 40 x 10 with the inside radius 5, 3 points for a mm. `wall`: how thick it is drawn, in mm; its outer round has the
/// radius `outer` in mm, and its two walls have the sizes `said`.
fn strip(wall: f64, outer: f64, said: [Option<f64>; 2]) -> Drawing {
    let (x, y, w, r, s) = (100.0, 150.0, 3.0 * wall, 15.0, 3.0 * outer);
    let mut d = Drawing::new();
    d.solid = vec![
        [x, y, x, y + 120.0 - s],
        [x + s, y + 120.0, x + 120.0, y + 120.0],
        [x + 120.0, y + 120.0, x + 120.0, y + 120.0 - w],
        [x + 120.0, y + 120.0 - w, x + w + r, y + 120.0 - w],
        [x + w, y + 120.0 - w - r, x + w, y],
        [x + w, y, x, y],
        [440.0, y + 120.0 - w, 470.0, y + 120.0 - w],
    ];
    d.solid.extend(box_of(440.0, y, 470.0, y + 120.0));
    let inner = [x + w + r, y + 120.0 - w - r];
    d.arcs = vec![
        [x + s, y + 120.0 - s, s, FRAC_PI_2, FRAC_PI_2],
        [inner[0], inner[1], r, FRAC_PI_2, FRAC_PI_2],
    ];
    d.sizes = vec![
        across(40.0, x, x + 120.0, 300.0),
        down(40.0, y, y + 120.0, 80.0),
        across(10.0, 440.0, 470.0, 300.0),
        round("radius", 5.0, inner, r, [1.7, 2.3, 3.0]),
    ];
    let walls = [
        said[0].map(|v| across(v, x, x + w, 130.0)),
        said[1].map(|v| down(v, y + 120.0 - w, y + 120.0, 240.0)),
    ];
    d.sizes.extend(walls.into_iter().flatten());
    d
}

#[test]
fn the_outer_round_follows_from_the_wall_and_the_inside_radius() {
    // One size for the wall is enough: the other leg follows from the outer round.
    for said in [[Some(4.0); 2], [Some(4.0), None], [None, Some(4.0)]] {
        let file = strip(4.0, 9.0, said).file();
        built(&file, TOLD);
        assert_eq!(told(&file).matches(TOLD).count(), 1);
    }
}

#[test]
fn an_outer_round_with_its_size_is_as_before() {
    for (value, right) in [(9.0, true), (10.0, false)] {
        let mut d = strip(4.0, 9.0, [Some(4.0); 2]);
        d.sizes.push(round(
            "radius",
            value,
            [127.0, 243.0],
            27.0,
            [1.7, 2.3, 3.0],
        ));
        if right {
            built(&d.file(), "Will be built");
            assert!(!told(&d.file()).contains(TOLD));
        } else {
            asked(&d.file(), "do not add up");
        }
    }
}

#[test]
fn what_does_not_show_one_radius_is_a_question() {
    // No size for the wall, and another middle.
    asked(&strip(4.0, 9.0, [None; 2]).file(), "a round without a size");
    asked(
        &strip(4.0, 10.0, [Some(4.0); 2]).file(),
        "a round without a size",
    );
    // Two walls that are nearly equally thick, less apart than anybody can see on the paper.
    asked(
        &strip(4.0, 9.0, [Some(4.0), Some(4.05)]).file(),
        "do not add up",
    );
    // Drawn 10 mm, and the sizes say 9.
    let file = strip(5.0, 10.0, [Some(4.0); 2]).file();
    asked(&file, "not drawn as large as the wall makes it");
    for words in ["about 10 mm in radius", "is 9 mm"] {
        assert!(told(&file).contains(words), "{words}: {}", told(&file));
    }
}
