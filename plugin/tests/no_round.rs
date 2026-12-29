//! A radius that is marked by hand at a round which the file has as straight strokes (#89): the builder takes the strokes for the
//! round, or says that they are no arc. "Only dashed lines" is said only when dashed lines show it. The sheet is the made-up one of
//! tests/drawings/shop.py.
//! Provenance: original code.

mod common;

use common::shop::{edges, shop};
use common::{asked, built, draw, set, told};
use serde_json::{Value, json};
use std::f64::consts::PI;

const DASHED: &str = "only dashed lines show";
const NO_ARC: &str = "marked at lines that are no arc";
const NO_ROUND: &str = "marked where no outline is round";

/// Takes the two rounds of the front view out of the outlines: [x, y, radius, from, sweep] of each.
fn rounds(file: &mut Value) -> Vec<[f64; 5]> {
    let arcs = edges(file)["arcs"].as_array_mut().unwrap();
    let all: Vec<[f64; 5]> = arcs
        .iter()
        .map(|a| serde_json::from_value(a.clone()).unwrap())
        .collect();
    let round = |a: &[f64; 5]| (a[2] - 18.0).abs() < 0.1 && a[4] < 3.0;
    *arcs = all.iter().filter(|a| !round(a)).map(|a| json!(a)).collect();
    let out: Vec<[f64; 5]> = all.into_iter().filter(round).collect();
    assert_eq!(out.len(), 2);
    out
}

fn radius(file: &mut Value) -> &mut Value {
    let all = file["dimensions"].as_array_mut().unwrap();
    all.iter_mut().find(|d| d["kind"] == "radius").unwrap()
}

/// The sheet with each of these rounds as so many straight strokes, and three marks on the first one.
fn in_strokes(n: u32) -> Value {
    let mut file = shop();
    let all = rounds(&mut file);
    let on = |a: &[f64; 5], share: f64| {
        let t = a[3] + a[4] * share;
        [a[0] + a[2] * t.cos(), a[1] + a[2] * t.sin()]
    };
    let lines = edges(&mut file)["lines"].as_array_mut().unwrap();
    for a in &all {
        for i in 0..n {
            let ends = [i, i + 1].map(|i| on(a, f64::from(i) / f64::from(n)));
            lines.push(json!([ends[0][0], ends[0][1], ends[1][0], ends[1][1]]));
        }
    }
    radius(&mut file)["points"] = json!([0.1, 0.4, 0.8].map(|share| on(&all[0], share)));
    file
}

#[test]
fn a_marked_round_of_many_strokes_is_built() {
    for n in [20, 24, 90] {
        built(&in_strokes(n), "from the outline of the front view");
    }
}

#[test]
fn a_marked_round_of_few_strokes_is_said_to_be_no_arc() {
    // Twelve too: their middles are twice as far from the round as the builder takes for one.
    for n in [3, 4, 12] {
        let file = in_strokes(n);
        asked(&file, NO_ARC);
        assert!(!told(&file).contains("dashed"), "{n}: {}", told(&file));
    }
}

/// One more radius, with its marks around a place between the ribs of the front view, where nothing is drawn.
fn marked_between_the_ribs() -> Value {
    let mut file = shop();
    let marks = [[388.0, 560.0], [370.0, 578.0], [352.0, 560.0]];
    let mut other = radius(&mut file).clone();
    let new = json!({"id": "other", "key": "00000000000000ff", "points": marks, "words": null});
    set(&mut other, new);
    file["dimensions"].as_array_mut().unwrap().push(other);
    file
}

#[test]
fn a_mark_where_nothing_is_round_is_called_so() {
    let file = marked_between_the_ribs();
    asked(&file, NO_ROUND);
    assert!(!told(&file).contains("dashed"), "{}", told(&file));
}

#[test]
fn a_round_in_dashed_lines_is_still_called_so() {
    let mut file = marked_between_the_ribs();
    draw(
        &mut file,
        0.35,
        "dash",
        &[],
        &[[370.0, 560.0, 18.0, 0.0, PI]],
    );
    asked(&file, DASHED);
}
