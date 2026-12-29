//! What the page takes when a size is missing (#201): the same as the importer, and the person reads it before saving.
//! Provenance: original code.

#[path = "../../tests/common/mod.rs"]
mod common;

use common::sheet::{Drawing, across, box_of, down, round};
use pdf2sc_page::make::look;
use serde_json::{Value, json};
use std::f64::consts::TAU;

/// A plate of 80 x 40 x 10 mm with a hole in its middle that has no place, 3 points for a mm.
fn plate() -> Value {
    let [x, y, r] = [220.0, 210.0, 9.0];
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 150.0, 340.0, 270.0));
    d.solid.extend(box_of(440.0, 150.0, 470.0, 270.0));
    d.arcs.push([x, y, r, 0.0, TAU]);
    d.dashed
        .extend([y - r, y + r].map(|y| [440.0, y, 470.0, y]));
    d.sizes.extend([
        across(80.0, 100.0, 340.0, 300.0),
        down(40.0, 150.0, 270.0, 60.0),
        across(10.0, 440.0, 470.0, 300.0),
        round("diameter", 6.0, [x, y], r, [0.3, 2.4, 4.5]),
    ]);
    d.file()
}

/// As the page asks: it has read the sheet, and `more` is what else it says.
fn said(file: &Value, more: Value) -> Value {
    let mut asked = json!({"file": file, "unread": [], "texts": []});
    common::set(&mut asked, more);
    look(asked.to_string().as_bytes())
}

fn asks_for(what: &str, said: &Value) {
    let is = [&said["state"], &said["what"]];
    assert_eq!(is, [&json!("ask"), &json!(what)], "{said}");
}

#[test]
fn what_speaks_against_it_reaches_the_rule() {
    let file = plate();
    let line = json!([[100.0, 130.0], [220.0, 130.0]]);
    for more in [
        json!({"texts": ["DO NOT SCALE"]}),
        json!({"texts": ["SCALE", "NONE"], "boxes": [
            [[500.0, 400.0], [530.0, 400.0], [530.0, 392.0], [500.0, 392.0]],
            [[540.0, 400.0], [565.0, 400.0], [565.0, 392.0], [540.0, 392.0]],
        ]}),
        json!({"unread": [line]}),
        json!({"unread": null}),
    ] {
        asks_for("middle", &said(&file, more));
    }
}

#[test]
fn a_count_of_one_reaches_the_rule() {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 150.0, 340.0, 270.0));
    d.solid.extend(box_of(440.0, 150.0, 470.0, 270.0));
    for x in [160.0, 280.0] {
        d.arcs.push([x, 210.0, 9.0, 0.0, TAU]);
    }
    d.dashed
        .extend([201.0, 219.0].map(|y| [440.0, y, 470.0, y]));
    d.sizes.extend([
        across(80.0, 100.0, 340.0, 300.0),
        down(40.0, 150.0, 270.0, 60.0),
        across(10.0, 440.0, 470.0, 300.0),
        round("diameter", 6.0, [160.0, 210.0], 9.0, [0.3, 2.4, 4.5]),
        across(20.0, 100.0, 160.0, 130.0),
        across(60.0, 100.0, 280.0, 120.0),
        down(20.0, 150.0, 210.0, 370.0),
    ]);
    let file = d.file();
    assert_eq!(said(&file, json!({}))["state"], "can");
    let once = said(&file, json!({"counted": [3]}));
    assert_ne!(once["state"], "can", "{once}");
}

#[test]
fn a_hole_in_the_middle_is_marked_and_a_no_is_kept() {
    let file = plate();
    let can = said(&file, json!({}));
    assert_eq!(can["state"], "can", "{can}");
    assert_eq!(can["check"][0]["size"], 3);
    let why = can["check"][0]["why"].as_str().unwrap();
    assert!(why.contains("drawn in the middle of its view"), "{why}");
    asks_for("place", &said(&file, json!({"not_in_the_middle": true})));
}
