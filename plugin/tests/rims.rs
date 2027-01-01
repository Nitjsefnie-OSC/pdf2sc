//! Round bites around the rim of a turned part (#475): arcs in the view of the end, and no whole circles. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, round};
use common::{asked, built, told};
use pdf2sc_plugin::build::axis_holes::GAP;
use pdf2sc_plugin::build::bolt_circle::{COUNTS, NOT_EVEN};
use pdf2sc_plugin::build::plan::{Which, plan_with};
use pdf2sc_plugin::file::read;
use serde_json::Value;
use std::f64::consts::{PI, TAU};

const M: f64 = 210.0;
const END: [f64; 2] = [440.0, M];
/// In points, 2 for a mm: the radius of the rim, of a bite, and of the circle through the middles of the bites.
const RIM: f64 = 90.0;
const BITE: f64 = 18.0;
const RING: f64 = 96.0;

/// Half of the angle that a bite takes from the rim, and half of the angle of its own arc.
fn half(bite: f64) -> [f64; 2] {
    let rim = ((RING * RING + RIM * RIM - bite * bite) / (2.0 * RING * RIM)).acos();
    [rim, ((RING - RIM * rim.cos()) / bite).acos()]
}

/// The arc of a bite at this angle of the page.
fn bite(at: f64, radius: f64) -> [f64; 5] {
    let own = half(radius)[1];
    let [x, y] = [END[0] + RING * at.cos(), M + RING * at.sin()];
    [x, y, radius, at + PI - own, 2.0 * own]
}

/// A disc of 90 x 12 mm with a hub of 46 mm, 34 mm long over all. Four bites of 18 mm stand on a circle of 96 mm, so each is 6 mm
/// deep: 45 - (48 - 9). `off`: how far the one on the left is turned. First come the four bites and then the pieces of the rim.
fn knob(off: f64) -> Drawing {
    let mut d = Drawing::new();
    let take = half(BITE)[0];
    // The corners of the bites above and below, and of the one towards the eye; the deepest place of those above and below.
    let [far, near, deep] = [RIM * take.cos(), RIM * take.sin(), RING - BITE];
    for way in [1.0, -1.0] {
        let level = |r: f64, x: f64| {
            [
                x,
                M + way * r,
                if x == 100.0 { 124.0 } else { 168.0 },
                M + way * r,
            ]
        };
        d.solid
            .extend([level(far, 100.0), level(near, 100.0), level(46.0, 124.0)]);
        d.dashed.push(level(deep, 100.0));
    }
    for (x, r) in [(100.0, far), (124.0, far), (168.0, 46.0)] {
        d.solid.push([x, M - r, x, M + r]);
    }
    let at = [0.0, 0.25, 0.5, 0.75].map(|n| n * TAU);
    let at = [at[0], at[1], at[2] + off, at[3]];
    d.arcs.extend(at.map(|a| bite(a, BITE)));
    for (i, a) in at.iter().enumerate() {
        let next = if i == 3 { TAU } else { at[i + 1] };
        d.arcs
            .push([END[0], M, RIM, a + take, next - a - 2.0 * take]);
    }
    d.arcs.push([END[0], M, 46.0, 0.0, TAU]);
    let all = [0.3, 2.4, 4.5];
    let own = [PI - 0.9, PI, PI + 0.9];
    d.sizes.extend([
        across(34.0, 100.0, 168.0, 330.0),
        across(12.0, 100.0, 124.0, 315.0),
        round("diameter", 90.0, END, RIM, [0.5, 2.2, 4.0]),
        round("diameter", 46.0, END, 46.0, all),
        round("diameter", 18.0, [END[0] + RING, M], BITE, own)
            .times(4)
            .words("THRU EQ SP ON Ø96 B.C."),
    ]);
    d
}

/// The middles of the circles that are cut together.
fn cut(file: &Value) -> usize {
    let file = read(file.to_string().as_bytes()).ok().unwrap();
    let plan = plan_with(&file, Which::None).unwrap_or_else(|why| panic!("{why:?}"));
    let all = plan.steps.iter().filter(|s| s.1["center"].is_array());
    all.count()
}

#[test]
fn all_bites_of_the_note_are_cut_where_they_are_drawn() {
    let file = knob(0.0).file();
    built(&file, "a round bite at the rim ");
    built(&file, "(Ø18 mm) through, 4 times evenly on a circle of ");
    assert_eq!(cut(&file), 4);
    assert!(!told(&file).contains("shows its walls"), "{}", told(&file));
}

#[test]
fn without_a_word_that_they_go_through_it_is_said() {
    let mut d = knob(0.0);
    d.sizes[4].words = Some("EQ SP ON Ø96 B.C.");
    built(&d.file(), "shows its walls from face to face");
}

#[test]
fn another_count_is_a_question_with_both_numbers() {
    let asks = |d: &Drawing, numbers: &str| {
        asked(&d.file(), COUNTS);
        asked(&d.file(), numbers);
    };
    let mut d = knob(0.0);
    d.sizes[4].count = 5;
    asks(&d, "5 times, and 4 in ");
    // One is larger than the others.
    let mut d = knob(0.0);
    let [own, wide] = [BITE, 1.1 * BITE].map(|r| half(r)[0]);
    d.arcs[2] = bite(PI, 1.1 * BITE);
    d.arcs[5][4] -= wide - own;
    d.arcs[6][3] += wide - own;
    d.arcs[6][4] -= wide - own;
    asks(&d, "4 times, and 3 in ");
    // One is not drawn, as where a number stands over it.
    let mut d = knob(0.0);
    d.arcs.remove(2);
    asks(&d, "4 times, and 3 in ");
}

#[test]
fn bites_that_are_not_even_are_a_question() {
    asked(&knob(0.1).file(), NOT_EVEN);
}

#[test]
fn a_piece_of_the_rim_that_is_missing_is_a_question() {
    let mut d = knob(0.0);
    d.arcs.remove(5);
    asked(&d.file(), GAP);
}

/// A second flange as wide as the first: the view from the side shows no bite in it, and no word says which one the bites cut.
#[test]
fn a_flange_without_bites_is_a_question() {
    let mut d = knob(0.0);
    d.solid.retain(|l| l[0] != 168.0);
    for way in [1.0, -1.0] {
        d.solid.push([168.0, M + way * RIM, 192.0, M + way * RIM]);
    }
    d.solid
        .extend([168.0, 192.0].map(|x| [x, M - RIM, x, M + RIM]));
    d.sizes[0] = across(46.0, 100.0, 192.0, 330.0);
    d.sizes.push(across(12.0, 168.0, 192.0, 315.0));
    asked(&d.file(), "");
}
