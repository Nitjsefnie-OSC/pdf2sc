//! The made-up plate and its sheet, for the tests of the finder.
//! Provenance: original; the parts are made up here.
#![allow(dead_code)] // Each test file uses a part of it.

use pdf2sc_measured::{Doubt, Edges, Found, Lines, Round, Sheet, Unit, find, named};

pub const A4: [f64; 2] = [297.0, 210.0];
/// The usual frame of an A4 sheet that lies: 20 mm free at the left, 10 mm elsewhere.
pub const A4_FRAME: [f64; 2] = [267.0, 190.0];

/// A plate 80 x 50 x 8 with two holes of 6, or the same numbers in another unit: `one` mm for each, drawn at `k`.
pub fn plate(one: f64, k: f64, stretch: f64) -> Lines {
    let across = |places: &[f64]| places.iter().map(|p| 30.0 + p * one * k).collect();
    let up = |places: &[f64]| {
        places
            .iter()
            .map(|p| 40.0 + p * one * k * stretch)
            .collect()
    };
    Lines {
        edges: vec![
            Edges {
                way: pdf2sc_measured::Way::Across,
                at: across(&[0.0, 80.0, 10.0, 70.0]),
            },
            Edges {
                way: pdf2sc_measured::Way::Up,
                at: up(&[0.0, 50.0, 10.0, 40.0]),
            },
            Edges {
                way: pdf2sc_measured::Way::Across,
                at: across(&[100.0, 108.0]),
            },
        ],
        rounds: vec![
            Round {
                wide: 6.0 * one * k,
                high: 6.0 * one * k * stretch,
                arc: false
            };
            2
        ],
        error: 0.01,
        ..Lines::default()
    }
}

pub fn sheet(print: f64) -> Sheet {
    Sheet {
        unit: Some(Unit::Mm),
        scale: Some(1.0),
        paper: Some(A4),
        frame: Some(A4_FRAME.map(|side| side * print)),
        ..Sheet::default()
    }
}

pub fn doubts(found: &Found) -> Vec<Doubt> {
    named(&found.factor).collect()
}

pub fn near(a: f64, b: f64) -> bool {
    (a / b - 1.0).abs() < 2e-3
}

pub fn found(lines: &Lines, sheet: &Sheet) -> Found {
    find(lines, sheet).unwrap()
}
