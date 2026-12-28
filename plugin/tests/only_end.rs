//! A hole that only the view of its end shows, without a word about its depth, goes through and says so (#201); and each thing
//! that speaks against it leaves a question. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, ring, round};
use common::{after, asked, built, depth, told};
use pdf2sc_plugin::build::plan::plan;
use pdf2sc_plugin::build::unseen::{NO_STEP, ONLY_END};
use pdf2sc_plugin::build::walls::NO_DEPTH_AT_ALL;
use serde_json::Value;
use std::f64::consts::TAU;

const X: f64 = 100.0;
const Y: f64 = 150.0;
const MIDDLE: [f64; 2] = [190.0, 210.0];
const ALL: [f64; 3] = [0.3, 2.4, 4.5];

/// A plate of 80 x 40 x 10 mm from the front, from the right and from above, 3 points for a mm, with a hole of 6 mm. No line is hidden.
fn plate() -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(X, Y, X + 240.0, Y + 120.0));
    d.solid.extend(box_of(440.0, Y, 470.0, Y + 120.0));
    d.solid.extend(box_of(X, 60.0, X + 240.0, 90.0));
    d.arcs.push([MIDDLE[0], MIDDLE[1], 9.0, 0.0, TAU]);
    d.sizes.extend([
        across(80.0, X, X + 240.0, 300.0),
        down(40.0, Y, Y + 120.0, 60.0),
        across(30.0, X, MIDDLE[0], 130.0),
        down(20.0, Y, MIDDLE[1], 80.0),
        across(10.0, 440.0, 470.0, 300.0),
        round("diameter", 6.0, MIDDLE, 9.0, ALL),
    ]);
    d
}

/// The rule of the reason, and what speaks against the hole.
fn against(d: &Drawing, why: &str) {
    asked(&d.file(), NO_DEPTH_AT_ALL);
    asked(&d.file(), why);
}

#[test]
fn it_goes_through_and_the_part_says_that_nobody_said_so() {
    for d in [plate(), ring(None)] {
        let text = told(&d.file());
        assert!(text.starts_with("Will be built: "), "{text}");
        assert!(after(&text, "Assumed: ").contains(ONLY_END), "{text}");
    }
    built(&plate().file(), "hole_1_diameter (Ø6 mm), through");
    // With the word nothing is assumed, and with a depth it is that deep.
    let mut said = plate();
    said.sizes[5].words = Some("THRU");
    assert!(!told(&said.file()).contains(ONLY_END));
    let mut file = plate().file();
    depth(&mut file, "6 DEEP", 5);
    let text = told(&file);
    assert!(text.contains("hole_1_depth (6 mm deep)"), "{text}");
    assert!(!text.contains(ONLY_END), "{text}");
}

/// What the importer or the page has read and put into no size.
fn with_text(file: &Value, text: &str) -> Result<(), String> {
    let mut read = pdf2sc_plugin::file::read(file.to_string().as_bytes())
        .ok()
        .unwrap();
    read.texts.push(text.into());
    let made = plan(&read).map(|_| ());
    made.map_err(|why| format!("{} ({})", why.rule, why.about))
}

#[test]
fn a_depth_in_a_note_that_nobody_can_place_is_a_question() {
    for d in [plate(), ring(None)] {
        let mut noted = d.clone();
        noted.notes.push(("BORE DEPTH .50", "other", [400.0, 60.0]));
        against(&noted, "on the drawing stands \"BORE DEPTH .50\"");
        let file = d.file();
        assert_eq!(with_text(&file, "BREAK ALL EDGES 0.5"), Ok(()));
        let why = with_text(&file, "\u{21a7} 5").unwrap_err();
        assert!(why.starts_with(NO_DEPTH_AT_ALL), "{why}");
        // A text of the sheet names no size.
        let why = with_text(&file, "{0} DEEP").unwrap_err();
        assert_eq!(why.matches('{').count(), 1, "{why}");
        // A person's THRU wins.
        let mut said = d.clone();
        said.sizes.last_mut().unwrap().words = Some("THRU");
        assert_eq!(with_text(&said.file(), "\u{21a7} 5"), Ok(()));
    }
    // What stands at another hole is about that one.
    let mut two = plate();
    two.arcs.push([280.0, 240.0, 9.0, 0.0, TAU]);
    let other = round("diameter", 6.0, [280.0, 240.0], 9.0, ALL);
    two.sizes.extend([
        other,
        across(60.0, X, 280.0, 120.0),
        down(30.0, Y, 240.0, 70.0),
    ]);
    let mut file = two.file();
    depth(&mut file, "6 DEEP", 6);
    built(&file, ONLY_END);
}

#[test]
fn a_hidden_line_that_ends_inside_is_a_question() {
    let floor = [455.0, 201.0, 455.0, 219.0];
    let walls = [[455.0, 201.0, 470.0, 201.0], [455.0, 219.0, 470.0, 219.0]];
    let tip = [[455.0, 201.0, 450.0, 210.0], [455.0, 219.0, 450.0, 210.0]];
    let blind = [walls[0], walls[1], floor];
    for lines in [&blind[..], &walls, &[floor], &tip] {
        let mut d = plate();
        d.dashed.extend(lines);
        // The same in the view from above.
        let turned = |l: &[f64; 4]| [l[1] - 20.0, 530.0 - l[0], l[3] - 20.0, 530.0 - l[2]];
        d.dashed.extend(lines.iter().map(turned));
        against(&d, "ends inside the part");
    }
}

#[test]
fn hidden_lines_of_other_holes_only_are_a_question() {
    let mut d = plate();
    d.arcs.push([280.0, 240.0, 9.0, 0.0, TAU]);
    let other = round("diameter", 6.0, [280.0, 240.0], 9.0, ALL);
    d.sizes.extend([
        other.words("THRU"),
        across(60.0, X, 280.0, 120.0),
        down(30.0, Y, 240.0, 70.0),
    ]);
    built(&d.file(), ONLY_END);
    d.dashed
        .extend([231.0, 249.0].map(|y| [440.0, y, 470.0, y]));
    against(&d, "has hidden lines, and the view from ");
}

/// The view from the right is cut, and its hole is so deep: 440 is its back.
fn section(to: f64) -> Drawing {
    let mut d = plate();
    d.solid.extend([201.0, 219.0].map(|y| [to, y, 470.0, y]));
    if to > 440.0 {
        d.solid.push([to, 201.0, to, 219.0]);
    }
    let hatch = [160.0, 172.0, 184.0, 228.0, 240.0, 252.0];
    d.thin
        .extend(hatch.map(|y| [445.0, y + 10.0, 465.0, y - 10.0]));
    d
}

#[test]
fn a_section_with_a_floor_is_a_question() {
    let text = told(&section(440.0).file());
    assert!(text.starts_with("Will be built: "), "{text}");
    against(
        &section(455.0),
        "a line in the view from the right ends inside the part",
    );
    // The cut of a ring shows no bore, and its end does.
    let mut d = ring(None);
    let hatch = [140.0, 160.0, 180.0, 240.0, 260.0];
    d.thin
        .extend(hatch.map(|y| [104.0, y + 8.0, 120.0, y - 8.0]));
    let text = told(&d.file());
    assert!(text.starts_with("The part cannot be built: "), "{text}");
}

#[test]
fn a_counterbore_whose_step_nobody_knows_is_a_question() {
    let round_in = |r: f64| [MIDDLE[0], MIDDLE[1], r, 0.0, TAU];
    let mut inner = plate();
    inner.arcs.push(round_in(6.0));
    let drill = round("diameter", 4.0, MIDDLE, 6.0, ALL).words("THRU");
    inner.sizes.push(drill);
    let mut behind = plate();
    behind.dashed_arcs.push(round_in(15.0));
    let mut word = plate();
    word.sizes[5].words = Some("C'BORE");
    let mut turned = ring(None);
    turned.arcs.push([440.0, 210.0, 30.0, 0.0, TAU]);
    let mut turned_word = ring(None);
    turned_word.sizes[2].words = Some("C'BORE");
    for (n, d) in [inner, behind, word, turned, turned_word]
        .iter()
        .enumerate()
    {
        let text = told(&d.file());
        assert!(text.contains(NO_STEP), "{n}: {text}");
    }
}

#[test]
fn an_outline_with_a_step_as_wide_as_the_circle_is_a_question() {
    // A boss: from the front it is the same circle.
    let mut d = plate();
    d.solid.splice(
        4..8,
        [
            [440.0, Y, 470.0, Y],
            [470.0, Y, 470.0, 201.0],
            [470.0, 201.0, 485.0, 201.0],
            [485.0, 201.0, 485.0, 219.0],
            [485.0, 219.0, 470.0, 219.0],
            [470.0, 219.0, 470.0, Y + 120.0],
            [470.0, Y + 120.0, 440.0, Y + 120.0],
            [440.0, Y + 120.0, 440.0, Y],
        ],
    );
    d.sizes.push(across(15.0, 440.0, 485.0, 320.0));
    against(&d, "the outline of the view from the right has a step");
}

#[test]
fn a_view_of_the_other_face_without_the_circle_is_a_question() {
    // The same plate lies flat, and is seen from above and from below.
    let mut d = Drawing::new();
    for [y0, y1] in [[210.0, 240.0], [60.0, 180.0], [270.0, 390.0]] {
        d.solid.extend(box_of(X, y0, X + 240.0, y1));
    }
    d.solid.extend(box_of(440.0, 210.0, 560.0, 240.0));
    d.arcs.push([MIDDLE[0], 120.0, 9.0, 0.0, TAU]);
    d.sizes.extend([
        across(80.0, X, X + 240.0, 420.0),
        down(40.0, 60.0, 180.0, 60.0),
        down(10.0, 210.0, 240.0, 60.0),
        across(30.0, X, MIDDLE[0], 40.0),
        down(20.0, 60.0, 120.0, 80.0),
        round("diameter", 6.0, [MIDDLE[0], 120.0], 9.0, ALL),
    ]);
    against(&d, "the view from below does not show it");
}
