//! The made-up shop sheet of tests/drawings/shop.py, and its sizes by their place.
//! Provenance: original code.

use serde_json::Value;

pub fn shop() -> Value {
    serde_json::from_str(include_str!(
        "../../../format/examples/shop-sheet.pdf2sc.json"
    ))
    .unwrap()
}

/// The sizes of the sheet by where their dimension line begins: the page numbers them in the order in which it reads them,
/// and that can change.
const LENGTHS: [(&str, [f64; 2]); 8] = [
    ("total height", [594.0, 516.0]),
    ("middle height", [136.0, 534.0]),
    ("first gap", [690.0, 670.0]),
    ("rib", [744.0, 670.0]),
    ("slot", [780.0, 670.0]),
    ("other rib", [816.0, 670.0]),
    ("left foot", [190.0, 670.0]),
    ("right foot", [505.36, 670.0]),
];

fn is(d: &Value, name: &str) -> bool {
    match name {
        "wide end" => d["text"] == "Ø.750",
        "depth" => d["about"] == "depth",
        _ => {
            let place = LENGTHS.iter().find(|l| l.0 == name).unwrap().1;
            let on = |i: usize| d["points"][0][i].as_f64().unwrap_or(-99.0);
            let there = (0..2).all(|i| (on(i) - place[i]).abs() < 1.0);
            d["kind"] == "length" && there
        }
    }
}

pub fn by<'a>(file: &'a mut Value, name: &str) -> &'a mut Value {
    let mut all = file["dimensions"].as_array_mut().unwrap().iter_mut();
    all.find(|d| is(d, name)).unwrap()
}

pub fn without(file: &mut Value, names: &[&str]) {
    let all = file["dimensions"].as_array_mut().unwrap();
    let before = all.len();
    all.retain(|d| !names.iter().any(|name| is(d, name)));
    assert_eq!(before - all.len(), names.len());
}

/// The lines in the width of the outlines.
pub fn edges(file: &mut Value) -> &mut Value {
    let all = file["drawing"]["lines"].as_array_mut().unwrap();
    all.iter_mut()
        .find(|g| g["width"] == 1.0 && g["dash"] == "none")
        .unwrap()
}
