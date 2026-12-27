//! What the person has to see about a size before it is taken: that it does not fit, that somebody was
//! not sure, that the design has it as something else. Provenance: original code.

mod common;

use common::{made, make, open, plate, set};
use pdf2sc_plugin::file::Tolerance;
use pdf2sc_plugin::{comment, row, short, table};
use serde_json::{Value, json};

#[test]
fn a_radius_that_became_a_diameter_is_not_the_same() {
    let mut file = plate();
    let design = made(&file);
    file["dimensions"][1]["kind"] = json!("radius");
    let (_, rows) = open(&file, &design);
    assert!(!rows[1].settled);
    assert!(rows[1].remark.contains("Its comment says now: a diameter"));
}

#[test]
fn a_size_that_does_not_fit_its_marks_is_shown_before_and_after() {
    let mut file = plate();
    set(
        &mut file["dimensions"][0],
        json!({"text": "210", "value": 210}),
    );
    set(
        &mut file["dimensions"][1],
        json!({"text": "4.5", "value": 4.5}),
    );
    let (mut kept, rows) = open(&file, &[]);
    assert!(
        rows[0]
            .remark
            .contains("Does not fit its marks on the drawing: they measure 120 mm.")
    );
    assert!(
        rows[1].remark.contains("they measure 9 mm."),
        "{}",
        rows[1].remark
    );
    assert!(!rows[0].ticked && !rows[1].ticked && rows[2].ticked);
    table::tick(&mut kept, &[], "d1").unwrap();
    let design = make(&mut kept, &[]);
    assert!(
        design[0]
            .comment()
            .contains("does not fit its marks, which measure 120 mm")
    );
    file["drawing"]["scale"]["text"] = json!("121");
    assert!(
        open(&file, &[])
            .0
            .about
            .contains("The scale that was set may be wrong.")
    );
    file["drawing"]["scale"] = json!(null);
    let (kept, rows) = open(&file, &[]);
    assert!(rows[0].ticked && kept.about.contains("The scale was not set"));
}

#[test]
fn the_margin_is_the_one_of_the_page() {
    // web/page/judge.js: 2 % of the value, or 0.2 % of the page's longer side.
    for (value, fits) in [(122.0, true), (123.0, false), (118.0, true), (117.0, false)] {
        let mut file = plate();
        set(
            &mut file["dimensions"][0],
            json!({"text": value.to_string(), "value": value}),
        );
        assert_eq!(open(&file, &[]).1[0].ticked, fits, "{value}");
    }
    let bracket = include_str!("../../format/examples/bracket-not-finished.pdf2sc.json");
    let mut file: Value = serde_json::from_str(bracket).unwrap();
    let points = json!([[100, 100], [200, 100], [200, 200]]);
    for (value, fits) in [(45, true), (315, true), (47, true), (48, false)] {
        set(
            &mut file["dimensions"][1],
            json!({"text": value.to_string(), "value": value, "points": points}),
        );
        assert_eq!(open(&file, &[]).1[1].ticked, fits, "{value}");
    }
}

#[test]
fn a_formula_and_another_unit_stand_with_their_value() {
    let mut design = made(&plate());
    design[0].expression = "hole_diameter * 14".into();
    design[0].value = Some(126.0);
    design[2].expression = "0.5 in".into();
    design[2].value = Some(12.7);
    let (_, rows) = open(&plate(), &design);
    assert_eq!(rows[0].design, "hole_diameter * 14 = 126 mm");
    assert!(
        rows[0]
            .remark
            .contains("a formula there, and the tick replaces it")
    );
    assert_eq!(rows[2].design, "0.5 in = 12.7 mm");
    assert!(!rows[2].remark.contains("formula"));
    design[0].value = None;
    assert!(row::written(&design[0], None).contains("no value"));
}

#[test]
fn what_a_reader_was_not_sure_of_stands_in_the_table() {
    let mut file = plate();
    set(
        &mut file["dimensions"][0],
        json!({"text": "120 THK", "other_readings": ["126", "150"], "confirmed": false, "points": []}),
    );
    set(
        &mut file["dimensions"][1],
        json!({"corrected_from": {"text": "9", "value": 9}}),
    );
    set(
        &mut file["dimensions"][2],
        json!({"corrected_from": {"text": "10", "value": 100}}),
    );
    set(
        &mut file["dimensions"][3],
        json!({"about": "thread", "confirmed": false, "doubtful": true, "name": "bolt"}),
    );
    let (_, rows) = open(&file, &[]);
    for words in [
        "Nobody has confirmed it.",
        "Text on the drawing: \"120 THK\".",
        "\"126\" or \"150\"",
        "It has no place on the drawing.",
    ] {
        assert!(
            rows[0].remark.contains(words),
            "{words}: {}",
            rows[0].remark
        );
    }
    assert!(
        rows[1]
            .remark
            .contains("Corrected: its tolerance, how many times, or what stands beside it.")
    );
    assert!(rows[2].remark.contains("first read as \"10\" as 100"));
    assert_eq!(
        rows[3].remark,
        "A note about a thread, not a size. Nobody has confirmed it. Marked as doubtful: look at the drawing again. The file calls it \"bolt\"."
    );
    // Confirmed, but no plain number: the person looks at it before it is taken.
    file["dimensions"][0]["confirmed"] = json!(true);
    let (_, rows) = open(&file, &[]);
    assert!(rows[0].call.is_some() && !rows[0].ticked);
}

#[test]
fn the_title_block_is_shown() {
    let mut file = plate();
    file["drawing"]["title_block"]["revision"] = json!("C");
    let about = open(&file, &[]).0.about;
    assert_eq!(
        about,
        "The drawing is in millimeters, chosen by a person. Largest size: 120 mm wide (4.72 in). Part: Cover plate (made up). Revision: C. Material: Steel."
    );
}

#[test]
fn hidden_characters_and_tiny_numbers_stay_readable() {
    assert_eq!(short("a\u{202e}b\u{200b}\nc", 80), "a\u{fffd}b\u{fffd} c");
    let mut file = plate();
    file["dimensions"][0]["tolerance"] = json!({"upper": 5e-324, "lower": -5e-324});
    file["dimensions"][2]["text"] = json!("\u{202e}10");
    let (_, rows) = open(&file, &[]);
    assert_eq!(rows[0].size, "120 mm ±5e-324");
    assert!(
        !rows[2].ticked,
        "a text that is turned around is no plain number"
    );
    let t = |upper, lower| comment::tolerance(Tolerance { upper, lower });
    assert_eq!((t(0.2, 0.0), t(0.0, -0.0)), ("+0.2 0".into(), "±0".into()));
}
