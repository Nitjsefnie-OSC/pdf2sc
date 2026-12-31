//! A part with places of different height (#362) whose hole has no word about its depth: what speaks against a hole that goes through is a
//! question here too, as on a plate (#201). All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, round};
use pdf2sc_plugin::build::plan::plan;
use pdf2sc_plugin::build::unseen::ONLY_END;
use pdf2sc_plugin::build::walls::NO_DEPTH_AT_ALL;
use std::f64::consts::TAU;

/// Which views show the walls of the hole.
#[derive(Clone, Copy, PartialEq)]
enum Walls {
    Both,
    Side,
    None,
}

/// A block of 80 x 50 x 32 mm whose right end is 14 high, from 30 on, with a hole of 8 mm there: from the front, from above and from the
/// right, 3 points for a mm.
fn step(walls: Walls) -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend([
        [100.0, 346.0, 340.0, 346.0],
        [340.0, 346.0, 340.0, 304.0],
        [340.0, 304.0, 190.0, 304.0],
        [190.0, 304.0, 190.0, 250.0],
        [190.0, 250.0, 100.0, 250.0],
        [100.0, 250.0, 100.0, 346.0],
        [190.0, 60.0, 190.0, 210.0],
        [400.0, 304.0, 550.0, 304.0],
    ]);
    d.solid.extend(box_of(100.0, 60.0, 340.0, 210.0));
    d.solid.extend(box_of(400.0, 250.0, 550.0, 346.0));
    d.arcs.push([280.0, 135.0, 12.0, 0.0, TAU]);
    if walls != Walls::None {
        let side = [463.0, 487.0].map(|x| [x, 304.0, x, 346.0]);
        d.dashed.extend(side);
    }
    if walls == Walls::Both {
        let front = [268.0, 292.0].map(|x| [x, 304.0, x, 346.0]);
        d.dashed.extend(front);
    }
    d.sizes.extend([
        across(80.0, 100.0, 340.0, 390.0),
        across(30.0, 100.0, 190.0, 370.0),
        down(32.0, 250.0, 346.0, 60.0),
        down(14.0, 304.0, 346.0, 370.0),
        across(50.0, 400.0, 550.0, 370.0),
        across(60.0, 100.0, 280.0, 40.0),
        down(25.0, 60.0, 135.0, 70.0),
        round("diameter", 8.0, [280.0, 135.0], 12.0, [0.3, 2.4, 4.5]),
    ]);
    d
}

/// What is taken for granted, or the question. `text`: what stands on the sheet and is in no size.
fn made(d: &Drawing, text: Option<&str>) -> Result<Vec<String>, String> {
    let mut read = pdf2sc_plugin::file::read(d.file().to_string().as_bytes())
        .ok()
        .unwrap();
    read.levels = Some(0);
    read.texts.extend(text.map(String::from));
    let made = plan(&read).map(|p| p.assumed);
    made.map_err(|why| format!("{} ({})", why.rule, why.about))
}

#[test]
fn walls_from_face_to_face_say_that_it_goes_through() {
    let all = made(&step(Walls::Both), None).unwrap();
    assert!(all.iter().any(|t| t.contains("goes through")), "{all:?}");
}

#[test]
fn a_view_with_none_of_its_walls_is_a_question() {
    for text in [None, Some("12 DEEP")] {
        let why = made(&step(Walls::Side), text).unwrap_err();
        assert!(why.starts_with(NO_DEPTH_AT_ALL), "{why}");
        assert!(why.contains("shows none of it"), "{why}");
    }
}

#[test]
fn a_depth_that_stands_on_the_sheet_is_a_question() {
    let bare = step(Walls::None);
    let all = made(&bare, None).unwrap();
    assert!(all.iter().any(|t| t.ends_with(ONLY_END)), "{all:?}");
    let why = made(&bare, Some("12 DEEP")).unwrap_err();
    assert!(why.contains("on the drawing stands \"12 DEEP\""), "{why}");
}

#[test]
fn a_counterbore_without_its_depth_is_a_question() {
    let mut d = step(Walls::Both);
    d.arcs.push([280.0, 135.0, 21.0, 0.0, TAU]);
    assert!(made(&d, None).is_err());
}
