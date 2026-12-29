//! "When something is missing or does not fit" (#188) on made-up sheets: which guesses are tried, in which order, and how the part says
//! them. Each volume is school arithmetic.
//! Provenance: original code.

use crate::answers_tests::common::sheet::{
    Drawing, across, angle, clamp, plate_among_views, round_corner, step_in_lines,
};
use crate::answers_tests::said;
use crate::part::{ODD, Why};
use crate::report::Report;
use crate::sizes::Read;
use crate::tests::StandIn;
use crate::tried::{AT_FIRST, Answers, Doubt, STOP, Tried, tried};
use serde_json::{Value, json};
use std::f64::consts::FRAC_PI_4;

/// The sheet as the web page saves it when a person has confirmed each size.
fn bytes(d: &Drawing) -> Vec<u8> {
    let mut file = d.file();
    for size in file["dimensions"].as_array_mut().expect("sizes") {
        size["confirmed"] = json!(true);
    }
    file.to_string().into_bytes()
}

fn made(d: &Drawing, thickness: Option<f64>, doubt: Doubt) -> Result<Tried, Why> {
    let mut file = pdf2sc_plugin::file::read(&bytes(d)).expect("a file");
    file.unread = Some(Vec::new());
    let read = Read {
        file,
        doubts: Default::default(),
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
        guesses: Default::default(),
    };
    tried(read, Answers { thickness, doubt }, &[]).1
}

/// The design, the first line and the rows. SolidCraft's part is that of `d` itself.
fn opened(d: &Drawing, options: Value) -> (Value, String, Vec<String>) {
    let solid = made(d, None, Doubt::Build).ok().map(|t| t.built.solid);
    let mut host = solid.as_ref().map(StandIn::new).unwrap_or_default();
    let out = crate::saved::open(&bytes(d), &options.to_string(), &mut host).expect("opened");
    said(&out.design, &out.report)
}

fn is_about(got: f64, right: f64) {
    assert!((got / right - 1.0).abs() < 1e-3, "{got}, not {right}");
}

fn hole(deep: f64) -> f64 {
    FRAC_PI_4 * 36.0 * deep
}

/// 80 x 40 x 30 mm with a hole, and no text gives the round corner of 8 mm that the view from the right shows. Measured there it is
/// in the part; a flat plate that somebody typed as 30 mm thick has none. One guess each: the person would get one by chance.
#[test]
fn two_parts_that_fit_equally_well_are_none_and_both_are_named() {
    let d = round_corner();
    let why = made(&d, Some(30.0), Doubt::Build).err().expect("no part");
    assert_eq!(why.rule, "two different parts that fit equally well");
    let both = [
        "By its views it is 80 x 30 x 40 mm, with 1 size measured",
        "As a flat plate it is 80 x 30 x 40 mm, cut right through",
    ];
    assert_eq!(why.about, format!("{}.", both.join(". ")));
    // A saved file has nothing measured, so the report is asked by itself.
    let mut report = Report::of_a_file();
    report.no_part(&why, None, Default::default());
    let report = report.json();
    let row = |i: usize| report["items"][i]["title"].as_str().expect("a row");
    assert_eq!(row(0), "No part: two different parts fit this drawing.");
    assert_eq!(row(1), format!("Look here: {}", both[0]));
    assert_eq!(row(2), both[1]);
}

/// Nobody typed how thick it is, and no edge says it: then only the views make a part, and its corner is measured.
#[test]
fn what_is_missing_is_measured_and_marked() {
    let tried = made(&round_corner(), None, AT_FIRST).map_err(|w| w.rule);
    let tried = tried.expect("a part");
    assert_eq!((tried.guesses.measured, tried.guesses.steps), (1, 1));
    let corner = 64.0 * (1.0 - FRAC_PI_4) * 80.0;
    let right = 80.0 * 40.0 * 30.0 - hole(30.0) - corner;
    is_about(tried.built.solid.volume(), right);
    let asks = |c: &&crate::part::Check| c.ask.starts_with("measured ");
    assert_eq!(tried.built.params.checks.iter().filter(asks).count(), 1);
}

/// With all its sizes the views need no guess, and nobody hears of a plate, also when a thickness was typed.
#[test]
fn no_guess_comes_before_all_others() {
    for typed in [None, Some(60.0)] {
        let tried = made(&clamp(8.0, true), typed, Doubt::Build).map_err(|w| w.rule);
        let guesses = tried.expect("a part").guesses;
        assert_eq!((guesses.steps, guesses.plate), (0, None));
    }
}

/// The first opening, with nothing chosen: a part, and it says what was taken in its name, in the first line, in the first rows and
/// at the size.
#[test]
fn a_plate_comes_from_the_first_opening_and_says_so_everywhere() {
    let d = plate_among_views();
    let tried = made(&d, None, AT_FIRST)
        .map_err(|w| w.rule)
        .expect("a part");
    let right = 10.0 * (80.0 * 40.0 - 20.0 * 12.0) - hole(10.0);
    is_about(tried.built.solid.volume(), right);
    let (design, summary, rows) = opened(&d, json!({}));
    assert_eq!(design["name"], "CHECK: part");
    let line = "Built as one flat plate, 10 mm thick. ";
    assert!(summary.starts_with(line), "{summary}");
    assert_eq!(rows[0], "Guess: it is one flat plate, 10 mm thick");
    let all = design["params"].as_array().expect("parameters").iter();
    let thick = all.clone().find(|p| p["name"] == "thickness");
    let comment = thick.and_then(|p| p["comment"].as_str());
    let comment = comment.expect("a comment");
    assert!(comment.starts_with("?? check this: "), "{comment}");
    assert!(comment.contains("one flat plate"), "{comment}");
}

#[test]
fn stop_builds_none_of_them_and_says_which_choice_does() {
    for (d, word) in [
        (plate_among_views(), "it could be a flat plate"),
        (
            angle(false, &[6.0], &[]),
            "one line does not fit the others",
        ),
    ] {
        assert!(made(&d, None, Doubt::Stop).is_err());
        let (design, summary, rows) = opened(&d, json!({"if_missing": STOP}));
        let name = design["name"].as_str().expect("a name");
        assert!(name.starts_with("NOT A FINISHED PART"), "{name}");
        let first = &rows[0];
        assert!(
            first.starts_with("No part: ") && first.contains(word),
            "{first}"
        );
        let choice = "choose \"Build it, and mark each guess\"";
        assert!(summary.contains(choice), "{summary}");
    }
}

/// Views that make a part with one odd line, and no plate: the line is a guess too, and it is the last one.
#[test]
fn one_odd_line_is_built_over_and_counted() {
    let d = angle(false, &[6.0], &[]);
    let stop = made(&d, None, Doubt::Stop).err().expect("a question");
    assert_eq!(stop.rule, ODD);
    let tried = made(&d, None, Doubt::Build).map_err(|w| w.rule);
    let tried = tried.expect("a part");
    assert_eq!((tried.guesses.steps, tried.guesses.plate), (1, None));
    is_about(tried.built.solid.volume(), (60.0 + 34.0) * 6.0 * 30.0);
}

/// Nothing on the sheet says how thick it is: that is the one thing that is still asked for, and typed it gives the plate.
#[test]
fn a_thickness_that_is_nowhere_is_asked_for() {
    let mut d = plate_among_views();
    d.sizes.remove(d.sizes.len() - 2);
    let (_, summary, rows) = opened(&d, json!({}));
    assert!(rows[0].starts_with("No part: "), "{rows:#?}");
    let next = "type its thickness.";
    assert!(summary.ends_with(next), "{summary}");
    let tried = made(&d, Some(7.0), Doubt::Build).map_err(|w| w.rule);
    let right = 7.0 * (80.0 * 40.0 - 20.0 * 12.0) - hole(7.0);
    is_about(tried.expect("a part").built.solid.volume(), right);
}

/// Two numbers at the edge: which one is no guess that anybody could check in the part.
#[test]
fn two_thicknesses_at_the_edge_are_a_question() {
    let mut d = plate_among_views();
    d.sizes.push(across(12.0, 440.0, 470.0, 320.0));
    assert!(made(&d, None, Doubt::Build).is_err());
}

/// With "Build it" and with "Stop", with a part and without: no row is about a choice that did nothing, and none is cut into several.
#[test]
fn each_row_is_whole_and_about_the_drawing() {
    let sheets = [
        plate_among_views(),
        step_in_lines(),
        angle(false, &[6.0], &[]),
        angle(true, &[6.0], &[34.0]),
        angle(false, &[6.0], &[6.0]),
    ];
    for d in &sheets {
        for options in [json!({}), json!({"if_missing": STOP})] {
            let (_, _, rows) = opened(d, options);
            for row in &rows {
                assert!(row.chars().count() <= 68, "{row}");
                for bad in ["\u{2026}", "not used", " tick"] {
                    assert!(!row.contains(bad), "{row}");
                }
            }
        }
    }
}
