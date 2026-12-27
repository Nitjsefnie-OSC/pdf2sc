//! The unit and the largest size stand above the table before anything is made, and say who chose the unit.
//! Provenance: original code.

mod common;

use common::{open, plate, set};
use pdf2sc_plugin::file::{Refused, read};
use serde_json::{Value, json};

fn about(file: &Value) -> String {
    open(file, &[]).0.about
}

#[test]
fn the_unit_says_where_it_is_from() {
    let mut file = plate();
    for (from, words) in [
        ("person", "millimeters, chosen by a person. Largest"),
        ("drawing", "millimeters, from the drawing. Largest"),
        ("last_time", "filled in as last time: please check"),
        ("default", "filled in: please check"),
    ] {
        file["drawing"]["unit_from"] = json!(from);
        let about = about(&file);
        assert!(about.starts_with("The drawing is in "), "{about}");
        assert!(about.contains(words), "{about}");
        assert!(
            about.contains("Largest size: 120 mm wide (4.72 in)."),
            "{about}"
        );
    }
}

#[test]
fn version_2_says_it_too_and_opens_without_it() {
    let text = include_str!("../../format/examples/plate-with-lines.pdf2sc.json");
    let mut file: Value = serde_json::from_str(text).unwrap();
    assert_eq!(file["version"], 2);
    assert!(about(&file).starts_with("The drawing is in millimeters, from the drawing. Largest"));
    file["drawing"]["unit_from"] = json!("default");
    assert!(about(&file).contains("filled in: please check"));
    file["drawing"]
        .as_object_mut()
        .map(|d| d.remove("unit_from"));
    assert!(about(&file).starts_with("The drawing is in millimeters. Largest"));
    for (unit, from) in [("mm", json!(null)), ("mm", json!("somebody"))] {
        set(
            &mut file["drawing"],
            json!({"unit": unit, "unit_from": from}),
        );
        assert!(read(file.to_string().as_bytes()).is_err(), "{from}");
    }
}

#[test]
fn a_file_from_before_says_only_the_unit() {
    let mut file = plate();
    file["drawing"]
        .as_object_mut()
        .map(|d| d.remove("unit_from"));
    assert!(about(&file).starts_with("The drawing is in millimeters. Largest size: 120 mm wide"));
}

#[test]
fn the_largest_size_in_both_units() {
    let mut file = plate();
    set(
        &mut file["dimensions"][0],
        json!({"value": 50, "text": "50"}),
    );
    assert!(about(&file).contains("50 mm wide (1.97 in)"));
    // Turned upright, the same length stands up: nobody knows whether that is a height or a depth.
    file["drawing"]["turn"] = json!(90);
    assert!(about(&file).contains("50 mm long (1.97 in)"));
    // A number that a program joined to no line counts only when there is no other.
    let reader = json!({"who": "reader", "name": "a reader"});
    set(
        &mut file["dimensions"][0],
        json!({"points": [], "read_by": reader}),
    );
    assert!(!about(&file).contains("50 mm"));
}

#[test]
fn inches_are_told_in_mm() {
    let mut file = plate();
    file["drawing"]["unit"] = json!("inch");
    for i in 0..3 {
        file["dimensions"][i]["unit"] = json!("inch");
    }
    let about = about(&file);
    assert!(
        about.contains("in inches, chosen by a person. Largest size: 120 in wide (3048 mm)"),
        "{about}"
    );
}

#[test]
fn a_wrong_origin_is_refused() {
    for (unit, from) in [
        (json!("mm"), json!("somebody")),
        (json!("mm"), json!(null)),
        (json!(null), json!("person")),
    ] {
        let mut file = plate();
        set(
            &mut file["drawing"],
            json!({"unit": unit, "unit_from": from, "scale": null}),
        );
        let refused = read(file.to_string().as_bytes()).err();
        assert!(matches!(refused, Some(Refused::Broken(_))), "{from}");
    }
}
