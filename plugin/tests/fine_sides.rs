//! A side that goes aside by less than two places that are told apart is built straight, and the panel says so (#78): the way of a file
//! that was saved from the web page. All sheets are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, L, P, across, box_of, down, round};
use common::{built, told};

const SAYS: &str = "a small side is drawn, and the part does not have it: ";
const LOOSE: &str = "the lines of this file are not exact";
const X: f64 = 200.0;
const Y: f64 = 350.0;

/// A bar of 100 x 20 x 20 mm, 3 points for a mm, whose end leans on one side by so many points. `more`: lines of its end view.
fn bar(lean: f64, more: &[L]) -> Drawing {
    let side = X + 360.0;
    let mut d = Drawing::new();
    d.solid.extend(box_of(X, Y, X + 300.0, Y + 60.0));
    d.solid.extend(box_of(X, Y - 120.0, X + 300.0, Y - 60.0));
    let end = [
        [side, Y],
        [side + 60.0 - lean, Y],
        [side + 60.0, Y + 60.0],
        [side, Y + 60.0],
    ];
    d.solid.extend(common::lines_of(&end));
    d.solid.extend(more);
    d.sizes.extend([
        across(100.0, X, X + 300.0, Y + 100.0),
        down(20.0, Y, Y + 60.0, X - 30.0),
        down(20.0, Y - 120.0, Y - 60.0, X - 30.0),
    ]);
    d
}

/// A shaft of 40 x 60 mm, 3 points for a mm, whose right end is thinner by so many points on each side.
fn shaft(thinner: f64) -> Drawing {
    let (m, r, right) = (300.0, 60.0, X + 180.0);
    let mut d = Drawing::new();
    let outline: [P; 4] = [
        [X, m - r],
        [right, m - r + thinner],
        [right, m + r - thinner],
        [X, m + r],
    ];
    d.solid.extend(common::lines_of(&outline));
    d.sizes.push(across(60.0, X, right, m + 100.0));
    d.sizes
        .push(round("diameter", 40.0, [X + 6.0, m], r, [0.3, 2.4, 4.5]));
    d
}

/// Every end of every line so far off, now to one side and now to the other.
fn shaken(mut d: Drawing, off: f64) -> Drawing {
    let mut n = 0_u32;
    for at in d.solid.iter_mut().flatten() {
        n = (n * 7 + 3) % 11;
        *at += off * (f64::from(n) / 5.0 - 1.0);
    }
    d
}

#[test]
fn a_slant_that_is_lost_is_named() {
    let straight = told(&bar(0.0, &[]).file());
    assert!(
        !straight.contains(SAYS) && !straight.contains(LOOSE),
        "{straight}"
    );
    built(&bar(0.1, &[]).file(), SAYS);
    built(&bar(0.02, &[]).file(), SAYS);
    let round = told(&shaft(0.0).file());
    assert!(!round.contains(SAYS), "{round}");
    built(&shaft(0.1).file(), SAYS);
}

#[test]
fn the_rounding_of_a_file_is_no_slant_and_what_stands_out_from_it_is_one() {
    let off = told(&shaken(bar(0.0, &[]), 0.01).file());
    assert!(!off.contains(SAYS) && !off.contains(LOOSE), "{off}");
    built(&shaken(bar(0.1, &[]), 0.01).file(), SAYS);
}

/// A curve that a program draws in straight pieces is nearly level where it turns back.
#[test]
fn the_pieces_of_a_curve_are_no_small_sides() {
    let (cx, cy) = (X + 390.0, Y + 200.0);
    let on = |i: u32| {
        let t = f64::from(i) * std::f64::consts::TAU / 90.0 + 0.004;
        [cx + 30.0 * t.cos(), cy + 20.0 * t.sin()]
    };
    let oval: Vec<P> = (0..90).map(on).collect();
    let text = told(&bar(0.0, &common::lines_of(&oval)).file());
    assert!(!text.contains(SAYS), "{text}");
}
