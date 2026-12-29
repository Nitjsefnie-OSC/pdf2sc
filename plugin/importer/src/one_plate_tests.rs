//! "One flat plate" as the person ticks it, or does not (#201), on a made-up sheet. With SolidCraft itself: ci/asked.py.
//! Provenance: original code.

use crate::answers_tests::{common, said};
use crate::saved;
use crate::tests::StandIn;
use common::sheet::{Drawing, across, plate_among_views, round_corner, step_in_lines};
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

/// The sheet with all sizes confirmed, after this change to its JSON.
fn changed(d: &Drawing, change: impl FnOnce(&mut Value)) -> Vec<u8> {
    let mut file = d.file();
    for size in file["dimensions"].as_array_mut().expect("sizes") {
        size["confirmed"] = json!(true);
    }
    change(&mut file);
    file.to_string().into_bytes()
}

fn opened(options: Value) -> (Value, String, Vec<String>, Option<f64>) {
    opened_from(&sheet(), options)
}

fn opened_from(bytes: &[u8], options: Value) -> (Value, String, Vec<String>, Option<f64>) {
    let read = crate::sizes::Read {
        file: pdf2sc_plugin::file::read(bytes).expect("a file"),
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
    let out = saved::open(bytes, &options.to_string(), &mut host).expect("opened");
    let (design, summary, rows) = said(&out.design, &out.report);
    (design, summary, rows, volume)
}

/// What a parameter says of the thickness.
fn comment(design: &Value) -> &str {
    let mut all = design["params"].as_array().expect("parameters").iter();
    let thick = all.find(|p| p["name"] == "thickness");
    let comment = thick.expect("the thickness")["comment"].as_str();
    comment.unwrap_or_default()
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

/// What was typed counts, and nobody has to find out alone that the drawing has another number.
#[test]
fn a_typed_thickness_that_differs_from_the_edge_is_marked_with_both_numbers() {
    let (design, _, rows, got) = opened(json!({"plate": true, "thickness": 8.0}));
    assert!((got.expect("a part") / volume(8.0) - 1.0).abs() < 1e-3);
    let row = "Thickness 8 mm: you typed it, and the edge of the plate says 10 mm";
    assert!(rows.iter().any(|r| r == row), "{rows:#?}");
    let check = "Check 8 mm: is it so thick? The edge of the plate says 10 mm";
    assert!(rows.iter().any(|r| r == check), "{rows:#?}");
    let its = comment(&design);
    assert!(
        its.starts_with("check this: ") && its.contains("10 mm"),
        "{its}"
    );
    assert!(rows.iter().all(|r| !r.contains("no size says it")));
}

#[test]
fn a_typed_thickness_that_the_edge_has_too_is_no_question() {
    let (design, _, rows, got) = opened(json!({"plate": true, "thickness": 10.0}));
    assert!((got.expect("a part") / volume(10.0) - 1.0).abs() < 1e-3);
    let row = "Thickness 10 mm: you typed it, and the edge of the plate says it too";
    assert!(rows.iter().any(|r| r == row), "{rows:#?}");
    assert!(rows.iter().all(|r| !r.contains("no size says it")));
    assert!(!comment(&design).starts_with("check this: "));
}

/// Two sizes at the edge that contradict each other: none is offered, and both are named.
#[test]
fn two_numbers_at_the_edge_are_both_named() {
    let mut d = plate_among_views();
    d.sizes.push(across(12.0, 440.0, 470.0, 320.0));
    let bytes = changed(&d, |_| ());
    let (_, _, rows, _) = opened_from(&bytes, json!({}));
    let all = rows.join(" ").replace("\u{2026} \u{2026} ", "");
    assert!(
        all.contains("The edge of the plate says 10 mm and 12 mm: type the right one"),
        "{all}"
    );
    let (design, _, _, got) = opened_from(&bytes, json!({"plate": true, "thickness": 10.0}));
    assert!((got.expect("a part") / volume(10.0) - 1.0).abs() < 1e-3);
    let its = comment(&design);
    assert!(
        its.starts_with("check this: ") && its.contains("12 mm"),
        "{its}"
    );
}

#[test]
fn the_question_names_the_thickness_at_the_edge_and_what_was_typed() {
    let (_, _, rows, _) = opened(json!({"thickness": 8.0}));
    let all = rows.join(" ").replace("\u{2026} \u{2026} ", "");
    assert!(all.contains("The edge of the plate says 10 mm"), "{all}");
    assert!(
        all.contains("The thickness that you typed, 8 mm: type it again with the tick"),
        "{all}"
    );
}

/// The same order as on the page (plugin/src/first.rs): with the projection there is a part with its step, and the plate has none.
#[test]
fn a_sheet_without_its_projection_is_asked_for_that_and_not_for_a_plate() {
    let bytes = changed(&step_in_lines(), |f| {
        f["drawing"]["projection"] = Value::Null
    });
    let (_, summary, rows, got) = opened_from(&bytes, json!({}));
    assert!(got.is_none());
    assert_eq!(
        rows[0],
        "No part: it does not say if it is first or third angle projection."
    );
    assert!(!summary.contains("flat plate"), "{summary}");
}

#[test]
fn a_round_corner_that_the_lines_show_is_asked_for_and_not_a_plate() {
    let bytes = changed(&round_corner(), |_| ());
    let mut file = pdf2sc_plugin::file::read(&bytes).expect("a file");
    file.unread = Some(Vec::new());
    let read = crate::sizes::Read {
        file,
        doubts: Default::default(),
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
    };
    let none = crate::answers::Answers::default();
    let why = crate::answers::answered(read, none, &[]).1.err();
    let why = why.expect("a question");
    let rule = "sizes that no text gives, and the lines of the drawing show them";
    assert_eq!(why.rule, rule);
    assert_eq!(why.about, "1 size was not found. The lines make it R8 mm.");
}
