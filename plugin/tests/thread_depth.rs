//! A thread whose note says how deep it is (#74): the hole gets that depth and says that the drill can go deeper, or the depth of
//! the drill when the note has both. What the note and the drawing do not say in one way is a question. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::tapped_plate;
use common::{after, made, told};
use pdf2sc_plugin::build::thread_depth::{CAN_BE_DEEPER, UNCLEAR};

fn said(deep: f64, note: &'static str) -> String {
    told(&tapped_plate(deep, note).file())
}

#[test]
fn one_depth_is_that_of_the_hole_and_says_what_it_leaves_open() {
    for note in ["M3 x 6 DEEP", "M3 ↧6"] {
        let text = said(6.0, note);
        assert!(text.starts_with("Will be built: "), "{note}: {text}");
        assert!(text.contains("(6 mm deep) deep"), "{note}: {text}");
        assert!(after(&text, "Assumed: ").contains(CAN_BE_DEEPER), "{text}");
    }
}

#[test]
fn the_depth_is_a_parameter() {
    let all = made(&tapped_plate(6.0, "M3 x 6 DEEP").file());
    let depth = all.iter().find(|p| p.name == "hole_1_depth");
    assert_eq!(depth.and_then(|p| p.value), Some(6.0));
}

#[test]
fn a_depth_of_the_drill_wins_and_nothing_is_assumed_about_it() {
    let text = said(8.0, "M3 6 DEEP, DRILL 8 DEEP");
    assert!(text.starts_with("Will be built: "), "{text}");
    assert!(text.contains("(8 mm deep) deep"), "{text}");
    assert!(!text.contains(CAN_BE_DEEPER), "{text}");
}

#[test]
fn a_drill_that_goes_through_makes_the_hole_go_through() {
    let text = said(10.0, "M3 6 DEEP, DRILL THRU");
    assert!(text.starts_with("Will be built: "), "{text}");
    assert!(text.contains(", through"), "{text}");
    assert!(!text.contains(CAN_BE_DEEPER), "{text}");
}

#[test]
fn a_view_that_shows_another_depth_is_a_question() {
    // From face to face, also when the note names the drill.
    for note in ["M3 x 6 DEEP", "M3 6 DEEP, DRILL 8 DEEP"] {
        let text = said(10.0, note);
        assert!(text.starts_with("The part cannot be built: "), "{text}");
        assert!(text.contains(UNCLEAR), "{note}: {text}");
        assert!(text.contains("walls from face to face"), "{note}: {text}");
    }
    // A floor where the note has none.
    let text = said(8.0, "M3 x 6 DEEP");
    assert!(text.starts_with("The part cannot be built: "), "{text}");
}

#[test]
fn a_depth_that_is_not_clear_is_a_question() {
    for note in ["M3 THRU 6 DEEP", "M3 6 DEEP 8 DEEP", "M3 .25 IN DEEP"] {
        let text = said(6.0, note);
        assert!(text.starts_with("The part cannot be built: "), "{text}");
        assert!(text.contains(UNCLEAR), "{note}: {text}");
    }
}

#[test]
fn a_depth_beyond_the_part_is_a_question() {
    let text = said(10.0, "M3 x 14 DEEP");
    assert!(text.starts_with("The part cannot be built: "), "{text}");
    assert!(
        text.contains("deeper than the views show the part"),
        "{text}"
    );
}

#[test]
fn a_depth_that_nobody_has_confirmed_builds_nothing() {
    let mut file = tapped_plate(6.0, "M3 x 6 DEEP").file();
    let last = file["dimensions"].as_array().unwrap().len() - 1;
    file["dimensions"][last]["confirmed"] = serde_json::json!(false);
    assert!(told(&file).contains("nobody has confirmed"));
}
