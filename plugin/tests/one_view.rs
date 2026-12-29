//! Plates with one view, whose thickness the person has typed (#148, #189), and the word CENTERED as an answer.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, one_view, round};
use common::{asked, built, depth, draw, set, size};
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
fn a_depth_in_a_note_is_a_question_here_too() {
    let mut file = one_view(200.0);
    placed(&mut file);
    thick(&mut file, 8.0);
    let n = size(&mut file, "note", 0.0, &[[400.0, 60.0]], None);
    let note =
        json!({"text": "BLIND", "about": "other", "value": null, "unit": null, "tolerance": null});
    set(&mut file["dimensions"][n], note);
    asked(&file, "on the drawing stands \"BLIND\"");
}

#[test]
fn a_hole_with_a_depth_keeps_it() {
    let mut file = one_view(200.0);
    placed(&mut file);
    thick(&mut file, 8.0);
    depth(&mut file, "5 DEEP", 2);
    built(&file, "deep");
}

/// A dashed circle is a hole from behind. The plate is no turned part because of it.
#[test]
fn a_dashed_circle_in_the_only_view_is_called_so() {
    for y in [220.0, 180.0] {
        let mut d = Drawing::new();
        d.solid.extend(box_of(100.0, 100.0, 500.0, 340.0));
        d.dashed_arcs
            .push([200.0, y, 20.0, 0.0, std::f64::consts::TAU]);
        d.sizes.extend([
            across(100.0, 100.0, 500.0, 380.0),
            down(60.0, 100.0, 340.0, 60.0),
            round("diameter", 10.0, [200.0, y], 20.0, [0.3, 2.4, 4.5]),
        ]);
        asked(&d.file(), "a round that only dashed lines show");
    }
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

/// The thickness is typed, so only the depth of a hole can say that it is wrong, or the other way round.
#[test]
fn a_hole_deeper_than_the_typed_thickness_is_no_part() {
    let with = |deep: &str| {
        let mut file = one_view(200.0);
        placed(&mut file);
        thick(&mut file, 10.0);
        depth(&mut file, deep, 2);
        file
    };
    for deep in ["12 DEEP", "10.1 DEEP", "300 DEEP"] {
        asked(&with(deep), "a hole that is deeper than the part is thick");
        let text = common::told(&with(deep));
        let number = deep.replace(" DEEP", " mm deep");
        assert!(text.contains(&number) && text.contains("10 mm"), "{text}");
    }
    let goes = "it is as deep as the part is thick there";
    built(&with("10 DEEP"), goes);
    let text = common::told(&with("9.9 DEEP"));
    assert!(text.starts_with("Will be built: "), "{text}");
    assert!(!text.contains(goes), "{text}");
}

/// Three views of a plate of 80 x 40 x 10 with a hole, and no dashed line that shows its floor.
#[test]
fn a_hole_deeper_than_the_views_show_is_no_part() {
    let with = |deep: &'static str| {
        let mut d = Drawing::new();
        d.solid.extend(box_of(100.0, 150.0, 340.0, 270.0));
        d.solid.extend(box_of(440.0, 150.0, 470.0, 270.0));
        d.solid.extend(box_of(100.0, 60.0, 340.0, 90.0));
        d.arcs
            .push([160.0, 210.0, 15.0, 0.0, std::f64::consts::TAU]);
        d.sizes.extend([
            across(80.0, 100.0, 340.0, 300.0),
            down(40.0, 150.0, 270.0, 60.0),
            across(10.0, 440.0, 470.0, 300.0),
            across(20.0, 100.0, 160.0, 285.0),
            down(20.0, 150.0, 210.0, 80.0),
            round("diameter", 10.0, [160.0, 210.0], 15.0, [0.3, 2.4, 4.5]),
        ]);
        let mut file = d.file();
        depth(&mut file, deep, 5);
        file
    };
    let goes = "it is as deep as the part is thick there";
    let text = common::told(&with("9 DEEP"));
    assert!(text.starts_with("Will be built: "), "{text}");
    assert!(!text.contains(goes), "{text}");
    built(&with("10 DEEP"), goes);
    asked(
        &with("12 DEEP"),
        "a hole that is deeper than the views show the part",
    );
    asked(&with("12 DEEP"), "(12 mm deep), the part is ");
}
