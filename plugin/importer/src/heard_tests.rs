//! A length for reference that says something else than the middle line (#383): where the hole of the finished part is, measured in the
//! body itself. The drawing's number wins, and two that contradict each other give no part.
//! Provenance: original code.

use crate::answers_tests::common::middle::{DOWN, PAPERS, Paper, WAYS, Way};
use crate::answers_tests::common::sheet::{Drawing, Said};
use crate::part::{Built, Why};
use crate::sizes::Read;
use crate::tried::{Answers, Doubt, tried};
use serde_json::json;

fn part(paper: &Paper, d: &Drawing, texts: &[&str], doubt: Doubt) -> Result<Built, Why> {
    numbered(paper, d, texts, doubt, None)
}

/// The same with this number of the drawing in the title block.
fn numbered(
    paper: &Paper,
    d: &Drawing,
    texts: &[&str],
    doubt: Doubt,
    number: Option<&str>,
) -> Result<Built, Why> {
    let mut file = d.file();
    if let Some(number) = number {
        file["drawing"]["title_block"]["drawing_number"] = json!(number);
    }
    let unit = json!(if paper.inch { "inch" } else { "mm" });
    file["drawing"]["unit"] = unit.clone();
    for size in file["dimensions"].as_array_mut().expect("sizes") {
        size["confirmed"] = json!(true);
        size["unit"] = unit.clone();
    }
    let mut file = pdf2sc_plugin::file::read(file.to_string().as_bytes()).expect("a file");
    file.unread = Some(Vec::new());
    file.texts = texts.iter().map(|t| t.to_string()).collect();
    let read = Read {
        file,
        doubts: Default::default(),
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
        guesses: Default::default(),
    };
    let thickness = Some(8.0);
    let tried = tried(read, Answers { thickness, doubt }, &[]).1;
    tried.map(|t| t.built)
}

/// The middles of the holes from the left end of the part, in the unit of the sheet.
fn holes(paper: &Paper, built: &Built) -> Vec<f64> {
    let [low, high] = built.solid.ends;
    let up = high[2] - DOWN * paper.wide() * paper.factor();
    let level = [0.0, (low[1] + high[1]) / 2.0, up];
    let spans = built.solid.along(level, 0);
    let middle = |a: f64, b: f64| ((a + b) / 2.0 - low[0]) / paper.factor();
    spans.windows(2).map(|w| middle(w[0][1], w[1][0])).collect()
}

fn are(paper: &Paper, d: &Drawing, right: &[f64], what: &str) {
    for doubt in [Doubt::Build, Doubt::Stop] {
        let built = part(paper, d, &[], doubt).unwrap_or_else(|w| panic!("{what}: {}", w.rule));
        let got = holes(paper, &built);
        let mut both = got.iter().zip(right);
        let same = got.len() == right.len() && both.all(|(a, b)| (a - b).abs() < 1e-4);
        assert!(same, "{what}: {got:?}, not {right:?}");
    }
}

fn with(mut d: Drawing, more: &[Said]) -> Drawing {
    d.sizes.extend(more.iter().cloned());
    d
}

#[test]
fn a_hole_beside_the_line_is_where_its_reference_says() {
    for paper in &PAPERS {
        let (middle, off) = (paper.wide() / 2.0, paper.little(true));
        let d = with(paper.one(off), &[paper.one_reference(off)]);
        are(paper, &d, &[middle + off], &format!("{paper:?}"));
    }
}

#[test]
fn a_hole_drawn_almost_even_is_where_its_reference_says() {
    for paper in &PAPERS {
        let (middle, by, off) = (paper.wide() / 2.0, paper.half(), paper.little(false));
        for way in WAYS {
            let d = with(paper.pair(off), &[paper.reference(way, off, 0.0)]);
            let right = [middle - by - off, middle + by];
            are(paper, &d, &right, &format!("{paper:?} {way:?}"));
        }
    }
}

#[test]
fn a_number_wins_over_an_even_drawing() {
    for paper in &PAPERS {
        let (middle, by, off) = (paper.wide() / 2.0, paper.half(), paper.little(false));
        let d = with(paper.pair(0.0), &[paper.reference(Way::Line, 0.0, off)]);
        let right = [middle - by - off, middle + by];
        are(paper, &d, &right, &format!("{paper:?}"));
    }
}

#[test]
fn one_that_agrees_changes_nothing() {
    for paper in &PAPERS {
        let (middle, by) = (paper.wide() / 2.0, paper.half());
        for way in WAYS {
            let d = with(paper.pair(0.0), &[paper.reference(way, 0.0, 0.0)]);
            let what = format!("{paper:?} {way:?}");
            are(paper, &d, &[middle - by, middle + by], &what);
            let built = part(paper, &d, &[], Doubt::Stop).map_err(|w| w.rule);
            let assumed = built.expect("a part").assumed.join("\n");
            assert!(!assumed.contains("for reference only"), "{assumed}");
        }
    }
}

#[test]
fn two_that_contradict_each_other_give_no_part() {
    for paper in &PAPERS {
        let off = paper.little(false);
        let two = [
            paper.reference(Way::Line, off, 0.0),
            paper.reference(Way::Line, off, off),
        ];
        let d = with(paper.pair(off), &two);
        for doubt in [Doubt::Build, Doubt::Stop] {
            let built = part(paper, &d, &[], doubt);
            assert!(built.is_err(), "{paper:?} {doubt:?}");
        }
    }
}

/// From the left end to the hole and from the hole to the line: together they say that the line is not in the middle, where it is drawn.
#[test]
fn two_that_contradict_the_line_together_have_a_mark() {
    for paper in &PAPERS {
        let off = paper.little(false);
        let two = [
            paper.reference(Way::Line, off, 0.0),
            paper.reference(Way::End, off, off),
        ];
        let d = with(paper.pair(off), &two);
        for doubt in [Doubt::Build, Doubt::Stop] {
            let built = part(paper, &d, &[], doubt).map_err(|w| w.rule);
            let built = built.expect("a part");
            let asked = built.params.asked;
            let of = |i: usize| asked.get(&i).map(|all| all.join(" "));
            for i in [5, 6] {
                let why = of(i).unwrap_or_default();
                assert!(why.contains("does not fit a middle line"), "{asked:?}");
            }
        }
    }
}

/// Whether the sheet with this text, and with this number of the drawing, gives its part and asks for no length.
fn silent(paper: &Paper, text: &str, number: Option<&str>) -> bool {
    let built = numbered(paper, &paper.pair(0.0), &[text], Doubt::Stop, number);
    built.is_ok_and(|b| {
        let mut asked = b.params.asked.values().flatten();
        !asked.any(|why| why.contains("No size was read for this length"))
    })
}

/// A distance in a note has no line, so nobody knows which place it is about: the middle line says nothing then, and a place that is
/// measured from the lines has its mark.
#[test]
fn a_distance_in_a_note_is_heard() {
    for paper in &PAPERS {
        for text in [
            "HOLES 62.14 APART",
            "2 HOLES ON 62.14 CENTERS",
            "LEFT HOLE 31.07 FROM CENTER LINE",
            "HOLE A AT X = 14.93",
            "HOLES 52.07 CENTER TO CENTER",
            "52.07 CTR TO CTR",
            "HOLES 52.07 O.C.",
            "HOLE PITCH 52.07",
            "HOLE DISTANCE 52.07",
            "HOLE CENTRE DISTANCE 52.07",
            "52.07 BETWEEN HOLES",
            "3. HOLE PITCH 2.053",
            "ENTRAXE 52,07",
            "HOLE PICTH 52.07",
        ] {
            assert!(!silent(paper, text, None), "{paper:?} {text}");
        }
        for text in [
            "REMOVE ALL BURRS",
            "\u{b1}0.2",
            "SCALE 1:1",
            "4X M6",
            "1018 STEEL",
            "12 THK",
            "2026-12-31",
            "SHEET 1 OF 2",
            "FINISH 125 RMS",
            "1. BREAK SHARP EDGES 0.5 MAX",
            "2X \u{d8}8 THRU",
        ] {
            assert!(silent(paper, text, None), "{paper:?} {text}");
        }
    }
}

/// What was read as the number of the drawing is none of its lengths, unless its own words say so.
#[test]
fn the_number_of_the_drawing_is_no_distance() {
    for paper in &PAPERS {
        let (number, words) = ("7714-22 K9", "HOLES 52.07 APART");
        assert!(!silent(paper, number, None), "{paper:?}");
        assert!(silent(paper, number, Some(number)), "{paper:?}");
        assert!(!silent(paper, words, Some(words)), "{paper:?}");
    }
}

/// The plate of 100 mm whose left hole belongs at 24.7: it looks even, and only a note says that it is not.
#[test]
fn a_hole_that_only_a_note_places_is_never_silent() {
    let paper = &PAPERS[0];
    for text in ["50.3 CENTER TO CENTER", "HOLE PITCH 50.3", "ENTRAXE 50,3"] {
        for doubt in [Doubt::Build, Doubt::Stop] {
            let Ok(built) = part(paper, &paper.pair(0.3), &[text], doubt) else {
                continue;
            };
            let right = (holes(paper, &built)[0] - 24.7).abs() < 1e-4;
            assert!(right || !built.params.asked.is_empty(), "{text} {doubt:?}");
        }
    }
}
