//! An edge that is drawn, but so small on the paper that it falls into the place beside it, is a question (#78). Before, the
//! part came out fuller than it is drawn, without a word. All sheets are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, L, P, across, box_of, down, round};
use common::{asked, built};

const RULE: &str = "an edge that is drawn too small to be built";
/// The left upper corner of the front view.
const X: f64 = 200.0;
const Y: f64 = 350.0;

fn loop_of(at: P, k: f64, corners: &[P]) -> Vec<L> {
    let spot = |p: &P| [at[0] + p[0] * k, at[1] + p[1] * k];
    let all: Vec<P> = corners.iter().map(spot).collect();
    common::lines_of(&all)
}

/// A bar of 100 mm, 3 points for a mm, with this end: from the front to the back, and from above. Its largest places are `wide`.
fn bar(wide: f64, end: &[P], edges: &[f64]) -> Drawing {
    let (k, w) = (3.0, 3.0 * wide);
    let mut d = Drawing::new();
    d.solid.extend(box_of(X, Y, X + 300.0, Y + w));
    d.solid.extend(box_of(X, Y - 60.0 - w, X + 300.0, Y - 60.0));
    let seen = edges
        .iter()
        .map(|u| [X, Y - 60.0 - u * k, X + 300.0, Y - 60.0 - u * k]);
    d.solid.extend(seen);
    d.solid.extend(loop_of([X + 360.0, Y], k, end));
    d.sizes.extend([
        across(100.0, X, X + 300.0, Y + w + 40.0),
        down(wide, Y, Y + w, X - 30.0),
        down(wide, Y - 60.0 - w, Y - 60.0, X - 30.0),
    ]);
    d
}

/// A plate of 60 x 40 x 10 mm, 3 points for a mm, from three views; this is its front view. `across_it`: where the views from
/// above and from the right have an edge, in mm.
fn plate(front: &[P], from_above: &[f64], from_right: &[f64]) -> Drawing {
    let mut d = Drawing::new();
    let (right, low, side) = (X + 180.0, Y + 120.0, X + 240.0);
    d.solid.extend(loop_of([X, Y], 3.0, front));
    d.solid.extend(box_of(X, Y - 90.0, right, Y - 60.0));
    d.solid.extend(box_of(side, Y, side + 30.0, low));
    let above = from_above.iter().map(|x| X + 3.0 * x);
    d.solid.extend(above.map(|x| [x, Y - 90.0, x, Y - 60.0]));
    let beside = from_right.iter().map(|y| Y + 3.0 * y);
    d.solid.extend(beside.map(|y| [side, y, side + 30.0, y]));
    d.sizes.extend([
        across(60.0, X, right, low + 50.0),
        down(40.0, Y, low, X - 50.0),
        across(10.0, side, side + 30.0, low + 50.0),
    ]);
    d
}

/// Two posts on a base; the right one ends so far below the left one.
fn posts(lower: f64) -> Drawing {
    let front = [
        [0.0, 0.0],
        [15.0, 0.0],
        [15.0, 20.0],
        [45.0, 20.0],
        [45.0, lower],
        [60.0, lower],
        [60.0, 40.0],
        [0.0, 40.0],
    ];
    let edges: &[f64] = if lower > 0.0 { &[lower, 20.0] } else { &[20.0] };
    let mut d = plate(&front, &[15.0, 45.0], edges);
    d.sizes.extend([
        across(15.0, X, X + 45.0, Y + 130.0),
        across(45.0, X, X + 135.0, Y + 140.0),
        down(20.0, Y, Y + 60.0, X - 10.0),
    ]);
    d
}

/// A shaft of 40 x 60 mm, 0.6 points for a mm, with this outline of its upper half: from the left, and out from the middle.
fn shaft(half: &[P]) -> Drawing {
    let (k, m) = (0.6, 300.0);
    let mut d = Drawing::new();
    let mut whole = vec![[0.0, 0.0]];
    whole.extend(half);
    whole.push([60.0, 0.0]);
    for ends in whole.windows(2) {
        for sign in [-k, k] {
            let [a, b] = [ends[0], ends[1]].map(|p| [X + p[0] * k, m + p[1] * sign]);
            d.solid.push([a[0], a[1], b[0], b[1]]);
        }
    }
    d.sizes.push(across(60.0, X, X + 36.0, m + 40.0));
    let at = [0.3, 2.4, 4.5];
    d.sizes
        .push(round("diameter", 40.0, [X + 6.0, m], 12.0, at));
    d
}

#[test]
fn a_tiny_end_view_keeps_its_slanted_sides_or_is_a_question() {
    // A trapezoid of 0.4 mm: each slanted side goes 0.3 points to the side. It was built as a square, a third too full.
    let end = [[0.1, 0.0], [0.3, 0.0], [0.4, 0.4], [0.0, 0.4]];
    asked(&bar(0.4, &end, &[0.1, 0.3]).file(), RULE);
    // A corner of 0.1 mm that is cut off is an edge of 0.4 points.
    let end = [[0.1, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [0.0, 0.1]];
    let mut cut = bar(1.0, &end, &[0.1]);
    cut.solid.push([X, Y + 0.3, X + 300.0, Y + 0.3]);
    asked(&cut.file(), RULE);
    // With corners where the sizes are, the same small bar is built as it is drawn.
    let end = [[0.0, 0.0], [0.4, 0.4], [0.0, 0.4]];
    let words = "cut to the outlines of the other views";
    built(&bar(0.4, &end, &[]).file(), words);
}

#[test]
fn two_edges_that_are_nearly_level_are_two_places() {
    built(&posts(0.0).file(), "a stepped block of");
    // 0.3 points lower: both posts were built equally high.
    asked(&posts(0.1).file(), RULE);
    // What a file rounds is one place.
    built(&posts(0.02).file(), "a stepped block of");
}

#[test]
fn a_window_with_a_slightly_slanted_side_is_a_question() {
    let front = [[0.0, 0.0], [60.0, 0.0], [60.0, 40.0], [0.0, 40.0]];
    let window = |lower: f64| {
        let mut d = plate(&front, &[], &[]);
        let corners = [
            [15.0, 10.0],
            [45.0, 10.0 + lower],
            [45.0, 20.0],
            [15.0, 20.0],
        ];
        d.solid.extend(loop_of([X, Y], 3.0, &corners));
        let walls = [15.0, 45.0].map(|x| X + 3.0 * x);
        d.dashed.extend(walls.map(|x| [x, Y - 90.0, x, Y - 60.0]));
        let floors = [10.0, 20.0].map(|y| Y + 3.0 * y);
        d.dashed
            .extend(floors.map(|y| [X + 240.0, y, X + 270.0, y]));
        d.sizes.extend([
            across(15.0, X, X + 45.0, Y + 130.0),
            across(45.0, X, X + 135.0, Y + 140.0),
            down(10.0, Y, Y + 30.0, X - 10.0),
            down(20.0, Y, Y + 60.0, X - 20.0),
        ]);
        d.file()
    };
    built(&window(0.0), "window 1 in the front view, through");
    asked(&window(0.1), RULE);
}

#[test]
fn a_turned_part_keeps_a_slight_taper_and_a_small_chamfer_or_asks() {
    built(&shaft(&[[0.0, 20.0], [60.0, 20.0]]).file(), "a turned part");
    // 0.5 points narrower at one end, which is 1.7 mm on the part: a full cylinder was built.
    asked(&shaft(&[[0.0, 20.0], [60.0, 19.2]]).file(), RULE);
    let chamfer = [[0.0, 20.0], [59.2, 20.0], [60.0, 19.2]];
    asked(&shaft(&chamfer).file(), RULE);
}
