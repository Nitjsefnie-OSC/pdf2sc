//! Plates with one view, whose thickness the person has typed (#148, #189), and the word CENTERED as an answer.
//! Provenance: original code.

mod common;

use common::{asked, built, depth, draw, set, sheet::one_view, size};
use serde_json::{Value, json};

fn thick(file: &mut Value, value: f64) {
    let n = size(file, "length", value, &[], None);
    set(&mut file["dimensions"][n], json!({"name": "thickness"}));
}

/// The place of the hole from the left end and from the upper one.
fn placed(file: &mut Value) {
    size(file, "length", 25.0, &[[100.0, 60.0], [200.0, 60.0]], None);
    size(
        file,
        "length",
        30.0,
        &[[540.0, 100.0], [540.0, 220.0]],
        None,
    );
}

#[test]
fn one_view_and_a_thickness_make_a_plate() {
    let mut file = one_view(200.0);
    placed(&mut file);
    asked(&file, "only one view");
    thick(&mut file, 8.0);
    built(&file, "a plate of");
    built(
        &file,
        "goes through: nothing beside its size says so, and its one view shows no depth",
    );
}

#[test]
fn a_hole_with_a_depth_keeps_it() {
    let mut file = one_view(200.0);
    placed(&mut file);
    thick(&mut file, 8.0);
    depth(&mut file, "5 DEEP", 2);
    built(&file, "deep");
}

#[test]
fn what_is_drawn_in_the_middle_is_a_question_until_somebody_says_it() {
    let mut file = one_view(300.0);
    thick(&mut file, 8.0);
    asked(&file, "a place without a size");
    file["dimensions"][2]["words"] = json!("CENTERED");
    built(&file, "a plate of");
    // The word does not move a hole that is drawn elsewhere.
    let mut file = one_view(200.0);
    thick(&mut file, 8.0);
    file["dimensions"][2]["words"] = json!("CENTERED");
    asked(&file, "");
}

/// Two views show how thick it is, so a length without a place would say nothing, or say it twice.
#[test]
fn with_two_views_a_thickness_without_a_place_is_refused() {
    let mut file = common::plate_with_lines();
    thick(&mut file, 8.0);
    asked(&file, "a size without a place on the drawing");
    let mut shaft = common::shaft();
    let middle = [[190.0, 300.0, 510.0, 300.0]];
    draw(&mut shaft, 0.5, "chain", &middle, &[]);
    thick(&mut shaft, 8.0);
    asked(&shaft, "a size without a place on the drawing");
}

/// Two holes that a size joins, and that no size joins to the outline: the places are still counted from its end.
#[test]
fn the_missing_length_goes_from_an_end_of_the_view() {
    let mut file = one_view(200.0);
    let hole = [380.0, 220.0, 20.0, 0.0, 360.0];
    draw(&mut file, 1.4, "none", &[], &[hole]);
    file["dimensions"][2]["count"] = json!(2);
    for (value, points) in [
        (45.0, [[200.0, 60.0], [380.0, 60.0]]),
        (30.0, [[540.0, 100.0], [540.0, 220.0]]),
    ] {
        size(&mut file, "length", value, &points, None);
    }
    thick(&mut file, 8.0);
    let text = file.to_string();
    let read = pdf2sc_plugin::file::read(text.as_bytes()).ok().unwrap();
    let why = pdf2sc_plugin::build::plan::plan(&read).err().unwrap();
    let gap = why.gap.unwrap();
    assert_eq!(gap.end, "the right edge of the front view");
    assert_eq!((gap.from, gap.to), ([500.0, 220.0], [380.0, 220.0]));
}
