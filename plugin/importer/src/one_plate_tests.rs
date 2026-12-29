//! "One flat plate" as the person ticks it, or does not (#201), on a made-up sheet. With SolidCraft itself: ci/asked.py.
//! Provenance: original code.

use crate::answers_tests::{common, said};
use crate::saved;
use crate::tests::StandIn;
use common::sheet::plate_among_views;
use serde_json::{Value, json};
use std::f64::consts::FRAC_PI_4;

/// `plate_among_views`, with all sizes confirmed.
pub fn sheet() -> Vec<u8> {
    let mut file = plate_among_views().file();
    for size in file["dimensions"].as_array_mut().expect("sizes") {
        size["confirmed"] = json!(true);
    }
    file.to_string().into_bytes()
}

pub fn volume(thick: f64) -> f64 {
    thick * (80.0 * 40.0 - 20.0 * 12.0 - FRAC_PI_4 * 36.0)
}

fn opened(options: Value) -> (Value, String, Vec<String>, Option<f64>) {
    let read = crate::sizes::Read {
        file: pdf2sc_plugin::file::read(&sheet()).expect("a file"),
        doubts: Default::default(),
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
    };
    let answers = crate::answers::Answers::new(&options);
    let made = crate::answers::answered(read, answers, &[]).1;
    let solid = made.and_then(crate::part::part).ok().map(|b| b.solid);
    let volume = solid.as_ref().map(|s| s.volume());
    let mut host = solid.as_ref().map(StandIn::new).unwrap_or_default();
    let out = saved::open(&sheet(), &options.to_string(), &mut host).expect("opened");
    let (design, summary, rows) = said(&out.design, &out.report);
    (design, summary, rows, volume)
}

#[test]
fn without_a_tick_there_is_no_part_and_the_report_asks() {
    let (_, summary, rows, volume) = opened(json!({"thickness": 10.0}));
    assert!(volume.is_none());
    let asks = "is it one flat plate, cut right through?";
    assert!(summary.contains(asks), "{summary}");
    assert!(summary.contains("\"One flat plate\""), "{summary}");
    let why = |r: &String| r.starts_with("Look here: one size was not found on the drawing");
    assert!(rows.iter().any(why), "{rows:#?}");
}

/// The number that is missing stands on the sheet, and nobody could read it: that is what to look at first.
#[test]
fn beside_a_number_that_cannot_be_read_the_report_does_not_ask() {
    let mut file = pdf2sc_plugin::file::read(&sheet()).expect("a file");
    file.unusable.push(pdf2sc_plugin::unusable::Unusable {
        kind: pdf2sc_plugin::file::Kind::Length,
        text: "8?".into(),
        value: None,
        points: Vec::new(),
    });
    let read = crate::sizes::Read {
        file,
        doubts: Default::default(),
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
    };
    let none = crate::answers::Answers::default();
    let why = crate::answers::answered(read, none, &[]).1.err();
    assert_eq!(why.expect("no part").rule, "a place without a size");
}

#[test]
fn a_tick_makes_the_plate_and_the_report_has_what_the_other_views_show() {
    let (design, summary, rows, got) = opened(json!({"plate": true, "thickness": 8.0}));
    assert!(summary.starts_with("The part is built"), "{summary}");
    assert!((got.expect("a part") / volume(8.0) - 1.0).abs() < 1e-3);
    let other = |r: &String| r.starts_with("What the other views show, because you said that it");
    assert!(rows.iter().any(other), "{rows:#?}");
    assert!(design["features"].as_array().is_some_and(|f| !f.is_empty()));
}

#[test]
fn a_thickness_from_the_edge_is_used_and_marked() {
    let (design, _, rows, got) = opened(json!({"plate": true}));
    assert!((got.expect("a part") / volume(10.0) - 1.0).abs() < 1e-3);
    let asks = |r: &String| r == "Check 10 mm: is it how thick the plate is?";
    assert!(rows.iter().any(asks), "{rows:#?}");
    // The sheet has dashed lines, in the view that was left out.
    assert!(rows.iter().all(|r| !r.contains("no dashed lines")));
    let all = design["params"].as_array().expect("parameters").iter();
    let mut all = all;
    let thick = all.find(|p| p["name"] == "thickness");
    let comment = thick.expect("the thickness")["comment"].as_str();
    assert!(comment.is_some_and(|c| c.starts_with("check this: ")));
}
