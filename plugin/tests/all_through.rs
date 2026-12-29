//! The note ALL HOLES THROUGH answers for each hole that has no depth of its own (#211). All drawings are made up.
//! Provenance: original code.

mod common;

use common::depth;
use common::sheet::{Drawing, across, box_of, down, pin, ring, round};
use pdf2sc_plugin::build::plan::{Plan, plan};
use pdf2sc_plugin::build::unseen::{NO_STEP, ONLY_END};
use pdf2sc_plugin::build::walls::NO_DEPTH_AT_ALL;
use serde_json::Value;
use std::f64::consts::TAU;

const NOTE: &str = "2. ALL HOLES THROUGH";
const ALL: [f64; 3] = [0.3, 2.4, 4.5];

/// A plate of 80 x 40 x 10 mm in three views, 3 points for a mm, with holes of 6 and 8 mm. No line is hidden.
fn plate() -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 150.0, 340.0, 270.0));
    d.solid.extend(box_of(440.0, 150.0, 470.0, 270.0));
    d.solid.extend(box_of(100.0, 60.0, 340.0, 90.0));
    let holes = [([190.0, 210.0], 9.0), ([280.0, 240.0], 12.0)];
    d.arcs
        .extend(holes.map(|(c, r): ([f64; 2], f64)| [c[0], c[1], r, 0.0, TAU]));
    d.sizes.extend([
        across(80.0, 100.0, 340.0, 300.0),
        down(40.0, 150.0, 270.0, 60.0),
        across(30.0, 100.0, 190.0, 130.0),
        down(20.0, 150.0, 210.0, 80.0),
        across(60.0, 100.0, 280.0, 120.0),
        down(30.0, 150.0, 240.0, 70.0),
        across(10.0, 440.0, 470.0, 300.0),
        round("diameter", 6.0, holes[0].0, 9.0, ALL),
        round("diameter", 8.0, holes[1].0, 12.0, ALL),
    ]);
    d
}

/// The plan of a sheet that has these texts too, or why there is none.
fn made(file: &Value, texts: &[&str]) -> Result<Plan, String> {
    let read = pdf2sc_plugin::file::read(file.to_string().as_bytes());
    let mut read = read.ok().unwrap();
    read.texts.extend(texts.iter().map(|t| t.to_string()));
    plan(&read).map_err(|why| why.rule)
}

fn asked(plan: &Plan) -> usize {
    let is = |t: &&String| t.ends_with(ONLY_END);
    plan.assumed.iter().filter(is).count()
}

#[test]
fn the_note_answers_for_each_hole_without_a_depth() {
    let file = plate().file();
    assert_eq!(asked(&made(&file, &[]).unwrap()), 2);
    let noted = made(&file, &[NOTE]).unwrap();
    assert_eq!(asked(&noted), 0, "{:?}", noted.assumed);
    let through = |p: &Plan| p.will.iter().filter(|w| w.ends_with(", through")).count();
    assert_eq!(through(&noted), 2, "{:?}", noted.will);
    // The part is the same one: only the questions are gone.
    let steps = |p: &Plan| serde_json::to_string(&p.steps).unwrap();
    assert_eq!(steps(&noted), steps(&made(&file, &[]).unwrap()));
}

#[test]
fn a_hole_with_a_depth_keeps_it() {
    let mut file = plate().file();
    depth(&mut file, "4 DEEP", 7);
    let noted = made(&file, &[NOTE]).unwrap();
    assert_eq!(asked(&noted), 0, "{:?}", noted.assumed);
    let will = noted.will.join("; ");
    assert!(will.contains("deep") && will.contains("through"), "{will}");
}

#[test]
fn the_note_counts_as_a_size_of_the_file_too_and_is_not_left_out() {
    let mut d = plate();
    d.notes.push((NOTE, "other", [400.0, 60.0]));
    let noted = made(&d.file(), &[]).unwrap();
    assert_eq!(asked(&noted), 0, "{:?}", noted.assumed);
    let not = noted.not.join("; ");
    assert!(!not.contains("ALL HOLES"), "{not}");
}

#[test]
fn an_exception_or_a_depth_in_another_text_takes_the_answer_back() {
    let file = plate().file();
    for more in ["EXCEPT \u{d8}8", "UNLESS TAPPED"] {
        assert_eq!(asked(&made(&file, &[NOTE, more]).unwrap()), 2, "{more}");
    }
    assert_eq!(
        asked(&made(&file, &["ALL HOLES THRU EXCEPT \u{d8}8"]).unwrap()),
        2
    );
    let why = made(&file, &[NOTE, "BORE DEPTH .50"]).err();
    assert_eq!(why.as_deref(), Some(NO_DEPTH_AT_ALL));
    // These words are at nearly each sheet, and take nothing out.
    let usual = "UNLESS OTHERWISE SPECIFIED DIMENSIONS ARE IN MM";
    assert_eq!(asked(&made(&file, &[NOTE, usual]).unwrap()), 0);
}

/// The note answers where the drawing is silent. Where it shows a floor or a step, one of the two is wrong, and that is asked.
#[test]
fn a_floor_or_a_step_that_is_drawn_is_still_a_question() {
    let mut floor = plate();
    floor.dashed.extend([
        [455.0, 201.0, 470.0, 201.0],
        [455.0, 219.0, 470.0, 219.0],
        [455.0, 201.0, 455.0, 219.0],
    ]);
    let mut step = plate();
    step.dashed_arcs.push([190.0, 210.0, 15.0, 0.0, TAU]);
    for (d, why) in [(floor, NO_DEPTH_AT_ALL), (step, NO_STEP)] {
        let file = d.file();
        assert!(made(&file, &[]).is_err());
        assert_eq!(made(&file, &[NOTE]).err().as_deref(), Some(why));
    }
    // The other hole is hidden from the side, and this one is drawn nowhere there.
    let mut silent = plate();
    let walls = [228.0, 252.0].map(|y| [440.0, y, 470.0, y]);
    silent.dashed.extend(walls);
    let file = silent.file();
    let why = made(&file, &[]).err();
    assert_eq!(why.as_deref(), Some(NO_DEPTH_AT_ALL));
    assert_eq!(asked(&made(&file, &[NOTE]).unwrap()), 0);
}

/// The bore of a ring is a hole. The outside of a pin is none, and THRU beside it would be a contradiction.
#[test]
fn on_a_turned_part_it_is_about_the_bore() {
    assert_eq!(asked(&made(&ring(None).file(), &[]).unwrap()), 1);
    assert_eq!(asked(&made(&ring(None).file(), &[NOTE]).unwrap()), 0);
    let pin = pin(Some("2 X 45°")).file();
    let will = |texts: &[&str]| made(&pin, texts).map(|p| p.will);
    assert_eq!(will(&[NOTE]), will(&[]));
    assert!(will(&[NOTE]).is_ok());
}
