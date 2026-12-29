//! Two arcs of one circle in a file that rounds its places (#188): each gets a radius and a middle of its own, and the one size at
//! one of them is for both. Two rounds that are not one circle stay two. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, round};
use pdf2sc_plugin::file::read;
use pdf2sc_plugin::kept::Kept;
use pdf2sc_plugin::{part, table};
use std::f64::consts::FRAC_PI_2;

const MIDDLE: [f64; 2] = [200.0, 220.0];
const HALF: f64 = 30.0;

fn told(d: &Drawing) -> String {
    let file = read(d.file().to_string().as_bytes()).ok().unwrap();
    let mut kept = Kept::new(file, None);
    table::start(&mut kept, &[]);
    let rows = table::rows(&kept, &[]);
    part::lines(&kept, &rows).join("\n")
}

/// The arc over a chord of 60 points at the height `y`, `high` points high at its middle: up on the paper, or down.
fn over(y: f64, high: f64, up: bool) -> [f64; 5] {
    let r = (HALF * HALF + high * high) / (2.0 * high);
    let sweep = 2.0 * (HALF / r).asin();
    let (way, toward) = if up {
        (1.0, 3.0 * FRAC_PI_2)
    } else {
        (-1.0, FRAC_PI_2)
    };
    let centre = y + way * (r - high);
    [MIDDLE[0], centre, r, toward - sweep / 2.0, sweep]
}

/// A key of 20 x 8 mm out of a round bar of 40 mm, 3 points for a mm: both ends are parts of one circle. `off`: by so many points the
/// middle of each end is off in the file. `more`: so many points more the lower end stands out, with the side view as long as that.
fn key(off: [f64; 2], more: f64) -> Drawing {
    let [x, y] = MIDDLE;
    let deep = (60.0_f64 * 60.0 - HALF * HALF).sqrt();
    let (top, bottom) = (y - deep, y + deep + more);
    let mut d = Drawing::new();
    for side in [x - HALF, x + HALF] {
        d.solid.push([side, top, side, bottom]);
    }
    let high = 60.0 - deep;
    d.arcs.push(over(top, high + off[0], true));
    d.arcs.push(over(bottom, high + off[1], false));
    d.solid
        .extend(box_of(340.0, y - 60.0, 364.0, y + 60.0 + more));
    for at in [top, bottom] {
        d.solid.push([340.0, at, 364.0, at]);
    }
    d.sizes.push(across(20.0, x - HALF, x + HALF, 310.0));
    d.sizes.push(across(8.0, 340.0, 364.0, 310.0));
    // At the upper end only.
    let at = [4.5, 4.7, 4.9];
    d.sizes.push(round("radius", 20.0, MIDDLE, 60.0, at));
    d.chain.push([x - 40.0, y, x + 40.0, y]);
    d.sizes.push(across(10.0, x - HALF, x, 325.0));
    d
}

#[test]
fn two_arcs_of_one_circle_have_its_size() {
    let right = told(&key([0.0, 0.0], 0.0));
    assert!(right.starts_with("Will be built: "), "{right}");
    assert!(!right.contains("are taken as one circle"), "{right}");
    for off in [[0.03, -0.03], [-0.03, 0.03], [0.0, 0.05]] {
        let [a, b] = [0, 1].map(|i| over(0.0, 8.04 + off[i], true)[2]);
        assert!((a - b).abs() > 0.3, "the two radii are not far apart");
        let told = told(&key(off, 0.0));
        assert!(told.contains("are taken as one circle"), "{told}");
        let will = |text: &str| text.lines().next().map(String::from);
        assert_eq!(will(&told), will(&right), "{off:?}");
    }
}

#[test]
fn two_rounds_that_are_no_one_circle_stay_two() {
    // The lower one stands 1.5 mm farther down: as large, and no part of that circle. Or it is higher over the same chord.
    for d in [key([0.0, 0.0], 4.5), key([0.0, 0.8], 0.0)] {
        let told = told(&d);
        assert!(told.starts_with("The part cannot be built: "), "{told}");
        assert!(told.contains("round"), "{told}");
    }
}
