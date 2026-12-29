//! A picture of a round part beside its views has ellipses for its circles, and no straight edge that runs aslant. It is left out by
//! itself and named, as the picture of a block (several.rs) is (#201). All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, down, ring};
use pdf2sc_plugin::file::read;
use pdf2sc_plugin::kept::Kept;
use pdf2sc_plugin::{part, table};

const LEFT_OUT: &str = "a picture of the part, seen aslant";

fn told(d: &Drawing) -> String {
    let file = read(d.file().to_string().as_bytes()).ok().unwrap();
    let mut kept = Kept::new(file, None);
    table::start(&mut kept, &[]);
    let rows = table::rows(&kept, &[]);
    part::lines(&kept, &rows).join("\n")
}

/// A whole ellipse in 32 steps, as the reader makes them from a curve. `turn`: the way of its long side, in radians.
fn ellipse(x: f64, y: f64, long: f64, short: f64, turn: f64) -> Vec<[f64; 4]> {
    let at = |i: u32| {
        let t = f64::from(i) * std::f64::consts::TAU / 32.0;
        let (a, b) = (long * t.cos(), short * t.sin());
        let (c, s) = (turn.cos(), turn.sin());
        [x + a * c - b * s, y + a * s + b * c]
    };
    let step = |i: u32| [at(i)[0], at(i)[1], at(i + 1)[0], at(i + 1)[1]];
    (0..32).map(step).collect()
}

/// The ring with these beside its views.
fn with(ovals: &[Vec<[f64; 4]>]) -> Drawing {
    let mut d = ring(None);
    d.solid.extend(ovals.concat());
    d
}

/// Its outside, and two bolt holes in it.
fn aslant() -> [Vec<[f64; 4]>; 3] {
    [
        ellipse(300.0, 480.0, 50.0, 30.0, 0.5),
        ellipse(275.0, 466.0, 5.0, 3.0, 0.5),
        ellipse(325.0, 494.0, 5.0, 3.0, 0.5),
    ]
}

#[test]
fn a_picture_of_a_round_part_is_left_out_and_named() {
    let alone = told(&ring(None));
    assert!(alone.starts_with("Will be built: "), "{alone}");
    let text = told(&with(&aslant()));
    assert!(text.starts_with("Will be built: "), "{text}");
    assert!(text.contains(LEFT_OUT), "{text}");
}

#[test]
fn an_oval_that_may_be_a_view_is_no_picture() {
    let [outside, hole, _] = aslant();
    // One oval can be the form of a part, also with a second edge around the same middle, and with one that lies another way.
    let edge = ellipse(300.0, 480.0, 40.0, 24.0, 0.5);
    let across_it = ellipse(275.0, 466.0, 5.0, 3.0, 2.0);
    for shape in [
        vec![outside.clone()],
        vec![outside.clone(), edge],
        vec![outside.clone(), across_it],
    ] {
        let text = told(&with(&shape));
        assert!(text.starts_with("The part cannot be built: "), "{text}");
        assert!(!text.contains(LEFT_OUT), "{text}");
    }
    // A size belongs to it.
    let mut d = with(&[outside, hole]);
    let [low, high] = [250.0, 350.0];
    d.sizes.push(across(33.0, low, high, 540.0));
    d.sizes.push(down(20.0, 450.0, 510.0, 230.0));
    let text = told(&d);
    assert!(text.starts_with("The part cannot be built: "), "{text}");
}
