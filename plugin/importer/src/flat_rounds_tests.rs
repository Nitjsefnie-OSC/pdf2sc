//! A hole that the file draws a little flatter than round (#598), all the way to the design: it is built as large as its number says,
//! and the name says `CHECK:` when the number does not fit both ways. The plate is the made-up one of `color_tests`. Original code.

use crate::color_tests::{VOLUME, built, with_hole};
use crate::tests::{MODEL, StandIn};
use crate::{Opened, open};
use serde_json::Value;
use std::f64::consts::TAU;

/// A ring of 32 strokes.
fn ring([x, y]: [f64; 2], [wide, high]: [f64; 2]) -> String {
    let on = |i: u32| {
        let t = TAU * f64::from(i) / 32.0;
        let begin = if i == 0 { "m" } else { "l" };
        format!(
            "{:.3} {:.3} {begin} ",
            x + wide * t.cos(),
            y + high * t.sin()
        )
    };
    (0..32).map(on).collect::<String>() + "h S\n"
}

/// The hole of 20 is 40 points wide on the sheet. `flat`: its height, as a share of that.
fn plate(flat: f64, more: &str) -> Vec<u8> {
    let hole = ring([200.0, 200.0], [20.0, 20.0 * flat]);
    with_hole(&hole, "0.6 0 0", 270.0, more)
}

fn opened(flat: f64, more: &str) -> (Value, Value) {
    let its = built(plate(flat, more)).unwrap_or_else(|why| panic!("{flat}: {why}"));
    let volume = its.solid.volume();
    assert!((volume / VOLUME - 1.0).abs() < 1e-3, "{flat}: {volume}");
    let mut host = StandIn::new(&its.solid);
    let Opened { design, report } =
        open(plate(flat, more), "x.pdf", MODEL, &mut host).expect("opened");
    (serde_json::from_str(&design).expect("a design"), report)
}

#[test]
fn a_hole_whose_number_fits_both_ways_has_no_mark() {
    for flat in [1.0, 0.99, 0.986] {
        let (design, report) = opened(flat, "");
        assert_eq!(design["name"], "", "{flat}: {report:#}");
    }
}

#[test]
fn a_hole_that_is_flatter_is_built_with_a_mark() {
    let (design, report) = opened(0.97, "");
    assert_eq!(design["name"], "CHECK: x", "{report:#}");
    let params = design["params"].as_array().expect("parameters").iter();
    let marked: Vec<String> = params
        .map(|p| p["comment"].to_string())
        .filter(|c| c.contains("drawn 3 % flatter than round"))
        .collect();
    assert_eq!(marked.len(), 1, "{design:#}");
    assert!(marked[0].contains("check this"), "{marked:?}");
}

/// Here it stands beside the views, so that there is no part: the report names it all the same.
#[test]
fn a_ring_without_a_size_has_a_row() {
    let plain = built(plate(1.0, "")).expect("a part");
    let mut host = StandIn::new(&plain.solid);
    let mut rows = |high: f64| {
        let more = format!("0 0 0 RG {}", ring([520.0, 320.0], [15.0, high]));
        let opened = open(plate(1.0, &more), "x.pdf", MODEL, &mut host).expect("opened");
        opened.report["items"].to_string()
    };
    let row = "Assumed: a round drawn 3 % flatter than round is a circle";
    let said = rows(14.55);
    assert!(said.contains(row), "{said}");
    assert!(!rows(15.0).contains("than round"));
}
