//! A view that was moved a little on the sheet (#188): the part is built, and a row says what was taken, from a PDF and from a file
//! that the web page saved. A made-up hinge pin. The rule itself: plugin/tests/in_line.rs. Original code.

use crate::both_tests::common::drawn::{leader, length};
use crate::both_tests::common::{text, with};
use crate::points::ROW;
use crate::saved;
use crate::tests::{MODEL, StandIn, built_from};
use crate::{Opened, open};
use serde_json::{Value, json};
use std::f64::consts::PI;

const ROW_SAYS: &str = "Assumed: a view a little out of line belongs to the others";

/// A pin of 40 x 100 mm, 2 points for a mm: from its side, and its end beside it, `by` points higher.
fn pin(by: f64) -> Vec<u8> {
    let side = "60 200 200 80 re S\n";
    let content = String::from(side)
        + &length("100", 60.0, 310.0, 200.0)
        + &leader("\\33040", 400.0, 240.0 + by, 40.0)
        + &text("ALL DIMENSIONS IN MM", 60.0, 60.0);
    with(&content).bytes()
}

fn row(opened: &Opened) -> Option<String> {
    let items = opened.report["items"].as_array().expect("items").iter();
    let mut its = items.filter(|i| i["title"] == ROW_SAYS);
    its.next()
        .map(|i| i["message"].as_str().expect("a text").to_string())
}

#[test]
fn the_part_from_a_pdf_is_built_and_the_row_says_why() {
    assert!(ROW_SAYS.chars().count() <= ROW);
    for (by, is_said) in [(0.0, false), (6.0, true), (-6.0, true)] {
        let built = built_from(pin(by));
        let volume = built.solid.volume();
        assert!((volume / (PI * 40_000.0) - 1.0).abs() < 1e-3, "{volume}");
        let mut host = StandIn::new(&built.solid);
        let opened = open(pin(by), "x.pdf", MODEL, &mut host).expect("opened");
        let said = row(&opened);
        assert_eq!(said.is_some(), is_said, "{by}: {said:?}");
        let more = "2.1 mm on paper out of line with the one beside it. Look whether it shows the same part";
        assert!(said.is_none_or(|s| s.contains(more)));
    }
}

#[test]
fn a_saved_file_goes_the_same_way() {
    let mut file: Value = serde_json::from_str(include_str!(
        "../../../format/examples/plate-with-lines.pdf2sc.json"
    ))
    .expect("JSON");
    let one = |kind: &str, value: f64, points: Value| {
        let mut d = file["dimensions"][0].clone();
        let change = json!({"kind": kind, "value": value, "text": value.to_string(), "points": points,
            "count": 1, "words": null, "tolerance": null, "id": format!("s{value}"), "key": format!("{:016x}", value as u64)});
        for (key, v) in change.as_object().expect("fields") {
            d[key] = v.clone();
        }
        d
    };
    let sizes = [
        one("length", 100.0, json!([[60, 90], [260, 90]])),
        one(
            "diameter",
            40.0,
            json!([[440, 166], [400, 206], [360, 166]]),
        ),
    ];
    file["dimensions"] = json!(sizes);
    file["drawing"]["scale"] =
        json!({"from": [60, 90], "to": [260, 90], "distance": 100, "text": "100"});
    let side = json!([
        [60, 120, 260, 120],
        [260, 120, 260, 200],
        [260, 200, 60, 200],
        [60, 200, 60, 120]
    ]);
    let end = json!([[400, 166, 40, 0, 2.0 * PI]]);
    file["drawing"]["lines"] = json!([{"width": 1.4, "dash": "none", "lines": side, "arcs": end}]);
    let mut host = StandIn::new(&built_from(pin(0.0)).solid);
    let bytes = file.to_string().into_bytes();
    let opened = saved::open(&bytes, "{}", &mut host).expect("opened");
    assert!(row(&opened).is_some(), "{:#}", opened.report);
}
