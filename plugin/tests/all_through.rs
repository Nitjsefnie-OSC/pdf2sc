//! The note ALL HOLES THROUGH answers for each hole that has no depth of its own (#211). All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, one_view, pin, ring, round};
use common::{depth, draw, set, size};
use pdf2sc_plugin::build::all_through::HAS_FLOOR;
use pdf2sc_plugin::build::floors::NOT_SHOWN;
use pdf2sc_plugin::build::plan::{Plan, plan};
use pdf2sc_plugin::build::unseen::{NO_STEP, ONLY_END};
use pdf2sc_plugin::build::walls::NO_DEPTH_AT_ALL;
use serde_json::{Value, json};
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
    // The sheet itself was read, and no dimension line lacks its number.
    read.unread = Some(Vec::new());
    plan(&read).map_err(|why| why.rule)
}

fn asked(plan: &Plan) -> usize {
    let is = |t: &&String| [ONLY_END, NOT_SHOWN].iter().any(|end| t.ends_with(end));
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

/// A bush of 40 x 30 mm with a bore of 20 mm. Dashed lines show that it is 10 mm deep: the part has it so, and that is asked.
#[test]
fn the_floor_of_a_turned_part_against_the_note_is_said() {
    let (middle, at) = ([440.0, 210.0], [0.3, 2.4, 4.5]);
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 150.0, 190.0, 270.0));
    let wide = [60.0, 30.0].map(|r| [middle[0], middle[1], r, 0.0, TAU]);
    d.arcs.extend(wide);
    d.dashed.extend([
        [100.0, 180.0, 130.0, 180.0],
        [130.0, 180.0, 130.0, 240.0],
        [130.0, 240.0, 100.0, 240.0],
    ]);
    d.sizes.extend([
        across(30.0, 100.0, 190.0, 300.0),
        across(10.0, 100.0, 130.0, 130.0),
        round("diameter", 40.0, middle, 60.0, at),
        round("diameter", 20.0, middle, 30.0, at),
    ]);
    let (with, without) = (made(&d.file(), &[NOTE]), made(&d.file(), &[]));
    let (with, without) = (with.unwrap(), without.unwrap());
    let floor = |p: &Plan| p.assumed.iter().filter(|t| t.contains(HAS_FLOOR)).count();
    assert_eq!(
        (floor(&with), floor(&without)),
        (1, 0),
        "{:?}",
        with.assumed
    );
    assert_eq!(with.will, without.will);
}

/// The rule of the question with the note on the sheet. Without the note there is one too: it takes no question away.
fn still_asked(file: &Value, what: &str) {
    for texts in [&[][..], &[NOTE]] {
        let why = made(file, texts).err();
        assert_eq!(why.as_deref(), Some(NO_DEPTH_AT_ALL), "{what}, {texts:?}");
    }
}

/// A plate of 100 x 60 x 8 mm with one view, which can show no floor.
fn flat() -> Value {
    let mut file = one_view(200.0);
    size(
        &mut file,
        "length",
        25.0,
        &[[100.0, 60.0], [200.0, 60.0]],
        None,
    );
    let up = [[540.0, 100.0], [540.0, 220.0]];
    size(&mut file, "length", 30.0, &up, None);
    let n = size(&mut file, "length", 8.0, &[], None);
    set(&mut file["dimensions"][n], json!({"name": "thickness"}));
    file
}

/// The reader puts a text to the size that is nearest.
#[test]
fn a_depth_beside_another_size_is_still_a_question() {
    for at in 0..3 {
        let mut d = ring(None);
        d.sizes.push(d.sizes[2].clone());
        assert_eq!(asked(&made(&d.file(), &[NOTE]).unwrap()), 0);
        d.sizes[at].words = Some("BORE DEPTH 5");
        still_asked(&d.file(), &format!("size {at}"));
    }
    let mut d = plate();
    d.sizes[0].words = Some("5 DEEP");
    still_asked(&d.file(), "a plate");
    let mut one = flat();
    assert_eq!(asked(&made(&one, &[NOTE]).unwrap()), 0);
    one["dimensions"][0]["words"] = json!("5 DEEP");
    still_asked(&one, "one view");
}

/// Each hole has its size, so the thread stays a note, and nothing else would ask about its depth.
#[test]
fn a_thread_note_with_a_depth_is_still_a_question() {
    let mut d = plate();
    d.notes.push(("M8 X 12 DEEP", "thread", [400.0, 60.0]));
    still_asked(&d.file(), "three views");
    let mut one = flat();
    let n = size(&mut one, "note", 0.0, &[[400.0, 60.0]], None);
    let note = json!({"text": "M8 X 12 DEEP", "about": "thread", "value": null, "unit": null, "tolerance": null});
    set(&mut one["dimensions"][n], note);
    still_asked(&one, "one view");
}

/// The view from the right is cut through the first hole, by the line of the cut.
#[test]
fn a_section_through_a_hole_that_shows_no_wall_is_still_a_question() {
    let mut d = plate();
    let hatch = [160.0, 172.0, 184.0, 228.0, 240.0, 252.0];
    d.thin
        .extend(hatch.map(|y| [445.0, y + 10.0, 465.0, y - 10.0]));
    assert_eq!(asked(&made(&d.file(), &[NOTE]).unwrap()), 0);
    d.chain.push([190.0, 125.0, 190.0, 295.0]);
    d.thin.extend([125.0, 295.0].map(|y| [190.0, y, 174.0, y]));
    still_asked(&d.file(), "a section");
}

/// An exception that the reader put beside a size, into a note about a thread or behind a number.
#[test]
fn an_exception_counts_wherever_it_stands() {
    let mut beside = plate();
    beside.sizes[0].words = Some("EXCEPT AS NOTED");
    let mut thread = plate();
    thread.notes.push(("EXCEPT M8", "thread", [400.0, 60.0]));
    for d in [beside, thread] {
        assert_eq!(asked(&made(&d.file(), &[NOTE]).unwrap()), 2);
    }
    let numbered = [NOTE, "3. EXCEPT \u{d8}8"];
    assert_eq!(asked(&made(&plate().file(), &numbered).unwrap()), 2);
}

/// One view shows no depth, but two circles about one middle are a step, and only one of them can go through.
#[test]
fn two_circles_about_one_middle_are_still_a_question() {
    let mut one = flat();
    let outer = [200.0, 220.0, 32.0, 0.0, 360.0];
    draw(&mut one, 1.4, "none", &[], &[outer]);
    let wide = [[232.0, 220.0], [200.0, 252.0], [168.0, 220.0]];
    size(&mut one, "diameter", 16.0, &wide, None);
    let asks = |texts: &[&str]| asked(&made(&one, texts).unwrap());
    assert_eq!([asks(&[]), asks(&[NOTE])], [2, 2]);
}

/// How often the list of what is not used names this.
fn named(plan: &Plan, text: &str) -> usize {
    plan.not.iter().filter(|t| t.contains(text)).count()
}

/// The holes go through as without the note, each keeps its mark, and the text that is the reason is named once.
fn is_open(file: &Value, texts: &[&str], reason: &str) {
    let (with, without) = (made(file, texts).unwrap(), made(file, &[]).unwrap());
    assert_eq!(with.assumed, without.assumed, "{texts:?}");
    assert!(asked(&with) > 0, "{texts:?}");
    let steps = |p: &Plan| serde_json::to_string(&p.steps).unwrap();
    assert_eq!(steps(&with), steps(&without), "{texts:?}");
    assert_eq!(named(&with, reason), 1, "{texts:?}: {:?}", with.not);
    assert_eq!(named(&with, "against ALL HOLES THROUGH"), 1, "{texts:?}");
}

/// No list has all words that take a hole out. The last three are in none of ours.
#[test]
fn a_text_that_is_not_understood_leaves_the_question() {
    let file = plate().file();
    for more in [
        "WITH THE EXCEPTION OF \u{d8}8",
        "3. \u{d8}8 HOLE EXCEPTED",
        "ONE WALL ONLY",
        "\u{d8}8 MERELY SPOTTED",
        "LID FACE",
        "QUERWAND BLEIBT ZU",
    ] {
        is_open(&file, &[NOTE, more], more);
        is_open(&file, &["1. DEBURR", more, NOTE], more);
        // The same as a note of the file.
        let mut d = plate();
        d.notes.push((more, "other", [400.0, 60.0]));
        is_open(&d.file(), &[NOTE], more);
    }
    // Beside a size.
    let mut d = plate();
    d.sizes[0].words = Some("LID FACE");
    is_open(&d.file(), &[NOTE], "LID FACE");
}

#[test]
fn a_note_that_says_more_is_none() {
    let file = plate().file();
    for note in ["2. ALL HOLES THRU ONE WALL", "ALL HOLES THRU LID FACE"] {
        let plan = made(&file, &[note]).unwrap();
        assert_eq!((asked(&plan), named(&plan, note)), (2, 1), "{note}");
    }
}

#[test]
fn the_usual_notes_of_a_sheet_ask_nothing() {
    let mut file = plate().file();
    let title = json!({"part_name": "COVER", "drawing_number": "4471-02", "revision": "C", "material": "6061-T6", "scale": "1:1"});
    file["drawing"]["title_block"] = title;
    let usual = [
        "NOTES:",
        "1. BREAK SHARP EDGES 0.5 MAX",
        NOTE,
        "3. DEBURR",
        "4. FINISH ALL OVER",
        "UNLESS OTHERWISE SPECIFIED DIMENSIONS ARE IN MM",
        "TOLERANCES \u{b1}0.3",
        "TITLE",
        "COVER",
        "4471-02",
        "REV C",
        "MATERIAL",
        "6061-T6",
        "SCALE",
        "1:1",
        "DO NOT SCALE DRAWING",
        "THIRD ANGLE",
        "DRAWN",
        "BY J. DOE",
        "SHEET 1 OF 1",
        "A",
        "4",
    ];
    let plan = made(&file, &usual).unwrap();
    assert_eq!(asked(&plan), 0, "{:?}", plan.assumed);
    assert_eq!(named(&plan, "ALL HOLES"), 0, "{:?}", plan.not);
}

/// A saved file has only what the page has put into it.
#[test]
fn without_the_other_texts_of_the_sheet_it_is_asked() {
    let file = plate().file();
    let mut read = pdf2sc_plugin::file::read(file.to_string().as_bytes())
        .ok()
        .unwrap();
    read.texts.push(NOTE.into());
    let plan = plan(&read).ok().unwrap();
    assert_eq!((asked(&plan), named(&plan, NOTE)), (2, 1), "{:?}", plan.not);
}

/// How many places a row from a zero names (#370) says nothing about a hole: it is no text that the builder does not know.
#[test]
fn places_from_a_zero_do_not_speak_against_the_note() {
    let mut file = plate().file();
    for (words, open) in [
        ("2 places from the zero", 0),
        ("for reference, 2 places from the zero", 0),
        ("2 places from the zero, SEE SHEET 2", 2),
    ] {
        file["dimensions"][2]["words"] = json!(words);
        let made = made(&file, &[NOTE]);
        assert_eq!(asked(&made.unwrap()), open, "{words}");
    }
}
