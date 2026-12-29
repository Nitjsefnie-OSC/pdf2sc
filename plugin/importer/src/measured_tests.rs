//! "Measure what is missing" as the person ticks it, or does not (#201), on the made-up plate of one_plate_tests.rs without some
//! of its sizes.
//! Provenance: original code.

use crate::answers::{Answers, answered};
use crate::answers_tests::common::sheet::{Drawing, across, box_of, down, round};
use crate::one_plate_tests::{sheet, volume};
use crate::part::{Built, Why, part};
use crate::sizes::Read;
use pdf2sc_plugin::file::read;

/// The places of the hole and of the window are missing, and how large the hole is: nothing measures a round by itself.
fn as_read(told: &str) -> Read {
    let mut file = read(&sheet()).expect("a file");
    file.unread = Some(Vec::new());
    file.texts.push(told.into());
    for i in [8, 7, 6, 5, 4, 3, 2] {
        file.dimensions.remove(i);
    }
    Read {
        file,
        doubts: Default::default(),
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
    }
}

fn made(typed: Answers, told: &str) -> Result<Built, Why> {
    answered(as_read(told), typed, &[]).1.and_then(part)
}

const PLATE: Answers = Answers {
    thickness: Some(10.0),
    middle: false,
    plate: true,
    measure: false,
    despite: false,
};

#[test]
fn without_the_tick_all_missing_sizes_are_one_list() {
    let why = made(PLATE, "").err().expect("a question");
    let rule = "sizes that no text gives, and the lines of the drawing show them";
    assert_eq!(why.rule, rule);
    let is = why
        .about
        .starts_with("7 sizes were not found. The lines make");
    assert!(is && why.about.contains("20 mm"), "{}", why.about);
}

#[test]
fn with_the_tick_they_are_in_the_part_and_each_is_marked() {
    let typed = Answers {
        measure: true,
        ..PLATE
    };
    let built = made(typed, "").map_err(|w| w.rule).expect("a part");
    assert!((built.solid.volume() / volume(10.0) - 1.0).abs() < 1e-3);
    let all = built.params.all.iter();
    let marked = all.filter_map(|p| p["comment"].as_str());
    let is = |c: &&str| c.starts_with("check this:") && c.contains("measured from the lines");
    assert_eq!(marked.filter(is).count(), 7);
    let asks = built.params.checks.iter();
    let asks = asks.filter(|c| c[0].contains(" mm: measured "));
    assert_eq!(asks.count(), 7);
}

#[test]
fn the_tick_does_not_count_on_a_sheet_that_forbids_it() {
    let typed = Answers {
        measure: true,
        ..PLATE
    };
    let told = "DO NOT SCALE DRAWING";
    let (rows, read) = answered(as_read(told), typed, &[]);
    assert!(read.is_err());
    let row = "\"Measure what is missing\" is ticked, and nothing was measured";
    assert!(rows.iter().any(|r| r[0] == row), "{rows:#?}");
}

/// Two questions: the plate, and then what is missing in it.
#[test]
fn the_plate_is_asked_about_first() {
    let why = made(Answers::default(), "").err().expect("a question");
    let rule = "views that make no part, and one of them could be a flat plate";
    assert_eq!(why.rule, rule);
}

/// All that is missing is said at once.
#[test]
fn a_thickness_that_is_missing_too_is_said_with_the_list() {
    // 100 x 60 mm, 3 points for a mm, with a hole of 10 mm. Of two smaller ones no text says anything.
    let mut d = Drawing::new();
    let whole = std::f64::consts::TAU;
    d.solid.extend(box_of(100.0, 100.0, 400.0, 280.0));
    for [x, y, r] in [
        [160.0, 130.0, 15.0],
        [340.0, 145.0, 9.0],
        [190.0, 250.0, 9.0],
    ] {
        d.arcs.push([x, y, r, 0.0, whole]);
    }
    d.thin.push([100.0, 320.0, 400.0, 320.0]);
    d.sizes.extend([
        across(100.0, 100.0, 400.0, 320.0),
        down(60.0, 100.0, 280.0, 60.0),
        round("diameter", 10.0, [160.0, 130.0], 15.0, [0.3, 2.4, 4.5]),
        across(20.0, 100.0, 160.0, 340.0),
        down(10.0, 100.0, 130.0, 40.0),
    ]);
    let mut file = d.file();
    for size in file["dimensions"].as_array_mut().expect("sizes") {
        size["confirmed"] = true.into();
    }
    let ask = |thickness: Option<f64>| {
        let mut read = as_read("");
        read.file = pdf2sc_plugin::file::read(file.to_string().as_bytes()).expect("a file");
        read.file.unread = Some(Vec::new());
        let typed = Answers {
            thickness,
            ..Answers::default()
        };
        let (rows, made) = answered(read, typed, &[]);
        (rows, made.err().expect("a question"))
    };
    let (_, why) = ask(None);
    let rule = "sizes that no text gives, and the lines of the drawing show them";
    assert_eq!(why.rule, rule);
    let too = "How thick it is was not found either: type it too. ";
    assert!(why.about.starts_with(too), "{}", why.about);
    let (rows, why) = ask(Some(5.0));
    assert!(!why.about.contains("How thick"), "{}", why.about);
    let row = "The thickness that you typed, 5 mm: type it again with the tick";
    assert!(rows.iter().any(|r| r[0] == row), "{rows:#?}");
}

#[test]
fn equal_sizes_stand_in_the_list_once() {
    let all = ["20 mm", "\u{d8}4 mm", "20 mm"].map(String::from);
    let list = crate::measured::listed(all.into_iter());
    assert_eq!(list, "20 mm (2 times), \u{d8}4 mm");
}
