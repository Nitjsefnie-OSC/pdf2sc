//! Which general tolerance a size gets: the plugin and the page give the same answer to each case in
//! format/general-cases.json (web/tests/holds.mjs is the other half).
//! Provenance: original code.

mod common;

use common::{plate, set};
use pdf2sc_plugin::file::read;
use pdf2sc_plugin::holds::{Whole, whole};
use serde_json::{Value, json};

#[test]
fn the_plugin_gives_what_the_page_shows() {
    let cases = include_str!("../../format/general-cases.json");
    let cases: Vec<Value> = serde_json::from_str(cases).unwrap();
    assert!(cases.len() > 60);
    for case in cases {
        let mut file = plate();
        let mut size = case["size"].clone();
        // The example is a file of version 1: there the words stand in the name.
        let words = size.as_object_mut().unwrap().remove("words").unwrap();
        if !words.is_null() {
            size["name"] = words;
        }
        size["points"] = json!([]);
        if size["name"].is_null() {
            size["name"] = json!("a size");
        }
        let unit = if size["unit"] == "inch" { "inch" } else { "mm" };
        let mut one = file["dimensions"][0].clone();
        set(&mut one, size);
        file["dimensions"] = json!([one]);
        file["drawing"]["unit"] = json!(unit);
        file["drawing"]["general_tolerance"] = json!({"from": "drawing", "text": "as drawn",
            "standard": case["standard"], "rules": case["rules"]});
        let file = read(file.to_string().as_bytes()).unwrap_or_else(|e| panic!("{case}: {e:?}"));
        let got = match whole(&file.dimensions[0], &file.drawing) {
            None => Value::Null,
            Some(Whole::None(why)) => json!({"none": why}),
            Some(Whole::Open(why)) => json!({"open": why}),
            Some(Whole::Gives { tolerance: t, .. }) => json!({"upper": t.upper, "lower": t.lower}),
        };
        let same = match (got.get("upper"), case["want"].get("upper")) {
            (Some(a), Some(b)) => {
                a.as_f64() == b.as_f64() && got["lower"].as_f64() == case["want"]["lower"].as_f64()
            }
            _ => got == case["want"],
        };
        assert!(same, "{case}: {got}");
    }
}
