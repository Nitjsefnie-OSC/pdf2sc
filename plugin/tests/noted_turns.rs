//! Turns that are taken out are a guess by their form (#367): a coarse groove, a worm or a spring has the same one. Only a note about a
//! thread as wide as they are drawn makes them sure; else the name of the part has to say that something can be missing.
//! Provenance: original code; school geometry of a helix.

mod common;

use common::{draw, set, shaft, size, told};
use pdf2sc_plugin::build::plan::plan;
use pdf2sc_plugin::file::read;
use serde_json::{Value, json};
use std::f64::consts::{PI, TAU};

const ROW: &str = "of the turns of a thread that are drawn one by one";
const STRANGE: &str = "no note names a thread as wide as they are";

/// Eight half turns around a level axis, from this place on.
fn turns([x, y]: [f64; 2], across: f64, pitch: f64) -> Vec<[f64; 4]> {
    let at = |i: usize, k: usize| {
        let turn = PI * k as f64 / 24.0;
        let along = i as f64 + turn / TAU;
        [x + pitch * along, y - across / 2.0 * turn.cos()]
    };
    let step = |i: usize, k: usize| {
        let ([a, b], [c, d]) = (at(i, k), at(i, k + 1));
        [a, b, c, d]
    };
    let one = |i: usize| (0..24).map(move |k| step(i, k));
    (0..8).flat_map(one).collect()
}

fn with_note(mut file: Value, text: &str) -> Value {
    let n = size(&mut file, "note", 0.0, &[[600.0, 60.0]], None);
    let more =
        json!({"text": text, "about": "thread", "value": null, "unit": null, "tolerance": null});
    set(&mut file["dimensions"][n], more);
    file
}

/// Whether the name of the part gets its CHECK for a line that can be an edge.
fn is_marked(file: &Value) -> bool {
    let read = read(file.to_string().as_bytes()).ok().unwrap();
    let plan = plan(&read).unwrap_or_else(|why| panic!("{why:?}"));
    let row = plan.not.iter().find(|t| t.contains(ROW)).expect("a row");
    assert_eq!(row.contains(STRANGE), plan.can_be_edge, "{row}");
    plan.can_be_edge
}

/// As wide as the outline, and thin. The shaft is 20 mm wide, which is 100 points.
#[test]
fn turns_on_a_turned_part_are_marked_without_their_note() {
    for width in [1.4, 0.5] {
        let mut file = shaft();
        draw(
            &mut file,
            width,
            "none",
            &turns([320.0, 300.0], 100.0, 12.5),
            &[],
        );
        assert!(is_marked(&file), "{width}: no note");
        for other in ["M6x1", "M30x3.5-6g", "1/4-20 UNC-2A"] {
            assert!(is_marked(&with_note(file.clone(), other)), "{other}");
        }
        for own in ["M20x2.5-6g", "M20x2.5", "M20"] {
            let noted = with_note(file.clone(), own);
            assert!(!is_marked(&noted), "{width}, {own}: {}", told(&noted));
        }
    }
}

/// Two threads, and the note of one of them.
#[test]
fn each_width_needs_its_own_note() {
    let mut file = shaft();
    for (x, across) in [(210.0, 100.0), (360.0, 60.0)] {
        draw(
            &mut file,
            0.5,
            "none",
            &turns([x, 300.0], across, 12.5),
            &[],
        );
    }
    let one = with_note(file, "M20x2.5-6g");
    assert!(is_marked(&one));
    assert!(!is_marked(&with_note(one, "M12x1.75-6g")));
}

/// The plate goes by its one outline alone (flat_plan.rs).
#[test]
fn turns_on_a_flat_plate_are_marked_too() {
    let text = include_str!("../../format/examples/flat-plate.pdf2sc.json");
    let mut file: Value = serde_json::from_str(text).unwrap();
    let all = file["drawing"]["lines"][0]["lines"].as_array_mut().unwrap();
    let lines = turns([500.0, 400.0], 40.0, 3.0);
    all.extend(lines.iter().map(|l| json!(l)));
    assert!(is_marked(&file));
}

/// A plate with two views, and thin turns on the one from the front.
#[test]
fn thin_turns_on_a_plate_are_marked() {
    let mut file = common::plate_with_lines();
    let outline = file["drawing"]["lines"][0]["lines"][0].clone();
    let at = |i: usize| outline[i].as_f64().unwrap();
    let middle = [(at(0) + at(2)) / 2.0 - 12.0, (at(1) + at(3)) / 2.0 + 30.0];
    draw(&mut file, 0.3, "none", &turns(middle, 20.0, 3.0), &[]);
    assert!(is_marked(&file));
}
