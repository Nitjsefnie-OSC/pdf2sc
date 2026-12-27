//! The general tolerance stands above the table with who said it, a size keeps its decimals, and a wrong one is refused.
//! Provenance: original code.

mod common;

use common::{made, open, plate, set};
use pdf2sc_plugin::file::{Refused, read};
use serde_json::{Value, json};

fn with(general: Value) -> Value {
    let mut file = plate();
    file["drawing"]["general_tolerance"] = general;
    file
}

fn rule(change: Value) -> Value {
    let mut rule = json!({"for": "decimals", "places": 2, "upper": 0.1, "lower": -0.1});
    set(&mut rule, change);
    rule
}

fn general(change: Value) -> Value {
    let mut general =
        json!({"from": "drawing", "text": ".XX ±.1", "standard": null, "rules": [rule(json!({}))]});
    set(&mut general, change);
    general
}

#[test]
fn it_says_who_said_it() {
    for (from, words) in [
        ("drawing", "General tolerance, from the drawing: .XX ±.1."),
        (
            "person",
            "General tolerance, typed by a person from the drawing: .XX ±.1.",
        ),
        (
            "assumed",
            "General tolerance ASSUMED, not on the drawing: .XX ±.1.",
        ),
    ] {
        let about = open(&with(general(json!({"from": from}))), &[]).0.about;
        assert!(about.contains(words), "{about}");
    }
    assert!(!open(&plate(), &[]).0.about.contains("General tolerance"));
}

#[test]
fn it_changes_no_number_and_is_named_in_the_comment() {
    let numbers = |file: &Value| -> Vec<_> {
        let all = made(file).into_iter();
        all.map(|p| (p.name.clone(), p.expression.clone()))
            .collect()
    };
    for (from, words) in [
        ("drawing", "general tolerance ±0.1 mm of the drawing"),
        (
            "assumed",
            "ASSUMED general tolerance ±0.1 mm, not on the drawing",
        ),
    ] {
        let all = json!({"from": from, "rules": [rule(json!({"for": "all", "places": null}))]});
        let file = with(general(all));
        assert_eq!(numbers(&plate()), numbers(&file));
        let comments: Vec<String> = made(&file).iter().map(|p| p.comment().into()).collect();
        assert!(comments.iter().any(|c| c.contains(words)), "{comments:?}");
    }
}

#[test]
fn the_decimals_stay() {
    let mut file = plate();
    file["drawing"]["unit"] = json!("inch");
    for i in 0..3 {
        file["dimensions"][i]["unit"] = json!("inch");
    }
    set(
        &mut file["dimensions"][0],
        json!({"value": 0.5, "text": ".500", "points": []}),
    );
    let made = made(&file);
    assert!(
        made.iter().any(|p| p.expression.contains(".500 in")),
        "{:?}",
        made.iter().map(|p| &p.expression).collect::<Vec<_>>()
    );
}

#[test]
fn a_wrong_one_is_refused() {
    let twice = json!([rule(json!({})), rule(json!({"upper": 0.2}))]);
    for change in [
        json!({"from": "somebody"}),
        json!({"text": ""}),
        json!({"rules": []}),
        json!({"standard": "ISO 2768-m"}),
        json!({"rules": twice}),
        json!({"rules": [rule(json!({"upper": -1}))]}),
        json!({"rules": [rule(json!({"places": 7}))]}),
        json!({"rules": [rule(json!({"for": "angle"}))]}),
        json!({"more": 1}),
    ] {
        let file = with(general(change.clone())).to_string();
        let found = read(file.as_bytes());
        assert!(matches!(found, Err(Refused::Broken(_))), "{change}");
    }
    assert!(read(with(Value::Null).to_string().as_bytes()).is_err());
}

#[test]
fn a_note_has_no_role() {
    let mut file = plate();
    file["dimensions"][0]["role"] = json!("basic");
    file["dimensions"][1]["role"] = json!("reference");
    assert!(read(file.to_string().as_bytes()).is_ok());
    file["dimensions"][3]["role"] = json!("basic");
    assert!(read(file.to_string().as_bytes()).is_err());
}
