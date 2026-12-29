//! What the panel says of a tolerance that a long plan leaves off, and why the note of a chamfer or of a thread gets no general one
//! (#80, #230). All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, pin, round};
use common::shop::shop;
use common::told;
use pdf2sc_plugin::build::plan::{Plan, plan};
use serde_json::{Value, json};
use std::f64::consts::TAU;

const COLUMNS: usize = 11;
const ROWS: usize = 4;

/// A plate of 80 x 40 x 10 mm with 44 holes, 3 points for a mm. Each hole has a size of its own, and so has each row and column.
fn many_holes() -> Value {
    let (x, y) = (100.0, 150.0);
    let mut d = Drawing::new();
    d.solid.extend(box_of(x, y, x + 240.0, y + 120.0));
    d.solid.extend(box_of(440.0, y, 470.0, y + 120.0));
    d.solid.extend(box_of(x, 60.0, x + 240.0, 90.0));
    d.sizes.extend([
        across(80.0, x, x + 240.0, 300.0),
        down(40.0, y, y + 120.0, 60.0),
        across(10.0, 440.0, 470.0, 300.0),
    ]);
    let at = |from: f64, i: usize, mm: f64| from + 3.0 * mm * i as f64;
    for i in 1..=COLUMNS {
        d.sizes
            .push(across(6.0 * i as f64, x, at(x, i, 6.0), 130.0));
    }
    for j in 1..=ROWS {
        d.sizes.push(down(8.0 * j as f64, y, at(y, j, 8.0), 80.0));
        for i in 1..=COLUMNS {
            let c = [at(x, i, 6.0), at(y, j, 8.0)];
            d.arcs.push([c[0], c[1], 3.0, 0.0, TAU]);
            let hole = round("diameter", 2.0, c, 3.0, [0.3, 2.4, 4.5]);
            d.sizes.push(hole.words("THRU"));
        }
    }
    general(
        d.file(),
        json!([{"for": "all", "places": null, "upper": 0.3, "lower": -0.3}]),
    )
}

fn general(mut file: Value, rules: Value) -> Value {
    file["drawing"]["general_tolerance"] =
        json!({"from": "drawing", "text": "as drawn", "standard": null, "rules": rules});
    file
}

fn plan_of(file: &Value) -> Plan {
    let read = pdf2sc_plugin::file::read(file.to_string().as_bytes());
    let made = plan(&read.ok().unwrap());
    made.unwrap_or_else(|why| panic!("{} ({})", why.rule, why.about))
}

#[test]
fn a_plan_that_would_be_too_long_says_which_tolerances_it_leaves_off() {
    let mut file = many_holes();
    let all = file["dimensions"].as_array().unwrap().clone();
    let holes: Vec<usize> = (0..all.len())
        .filter(|i| all[*i]["kind"] == "diameter")
        .collect();
    assert_eq!(holes.len(), COLUMNS * ROWS);
    // First without the general one, and then, when each hole has one of its own, without any.
    for own in [false, true] {
        if own {
            for i in &holes {
                file["dimensions"][*i]["tolerance"] = json!({"upper": 0.1, "lower": -0.1});
            }
        }
        let plan = plan_of(&file);
        assert!(plan.tolerated.is_empty(), "{own}: {:?}", plan.tolerated);
        assert!(holes.iter().all(|i| plan.left_off.contains(i)), "{own}");
        // The width of the plate stands in its outline.
        assert!(plan.left_off.contains(&0), "{own}: {:?}", plan.left_off);
        let text = told(&file);
        let words = "because with it on a dimension too the plan would be too long: ";
        assert!(text.contains(words), "{own}: {text}");
    }
}

#[test]
fn a_chamfer_with_two_numbers_of_decimals_gets_none_from_a_table_by_decimals() {
    let by_decimals = json!([
        {"for": "decimals", "places": 0, "upper": 0.5, "lower": -0.5},
        {"for": "decimals", "places": 1, "upper": 0.1, "lower": -0.1}
    ]);
    let all = json!([{"for": "all", "places": null, "upper": 0.3, "lower": -0.3}]);
    let unclear = "chamfer (2 mm): it is not clear how many decimals it has";
    for (note, rules, words) in [
        ("2 X 2.0", &by_decimals, unclear),
        (
            "2 X 2",
            &by_decimals,
            "chamfer (2 mm) general tolerance ±0.5 mm",
        ),
        ("2 X 2.0", &all, "chamfer (2 mm) general tolerance ±0.3 mm"),
    ] {
        let text = told(&general(pin(Some(note)).file(), rules.clone()));
        assert!(text.contains(words), "{note}: {text}");
    }
}

#[test]
fn the_drill_of_a_thread_says_why_it_gets_none() {
    let all = json!([{"for": "all", "places": null, "upper": 0.01, "lower": -0.01}]);
    let why = "a thread has limits of its own";
    let text = told(&general(shop(), all));
    let (_, none) = text
        .split_once("Without any tolerance: ")
        .unwrap_or_default();
    assert!(none.contains(why), "{text}");
    assert!(!told(&shop()).contains(why));
}
