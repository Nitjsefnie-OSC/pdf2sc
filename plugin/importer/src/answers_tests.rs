//! A plate that is drawn from one side, with what the person types into the form (#148, #188), and a file that the web page saved.
//! With SolidCraft itself: ci/test_import.py. Original code.

use crate::answers::{Answers, answered};
use crate::part::{Built, part};
use crate::sizes::{Source, read};
use crate::tests::{MODEL, StandIn};
use crate::{Opened, Want, open, saved};
use pdf2sc_plugin::mark::NAME;
use pdf2sc_reader::Drawing;
use serde_json::Value;
use std::f64::consts::FRAC_PI_4;

const THICK: f64 = 10.0;
const FILE: &[u8] = include_bytes!("../../../format/examples/plate-with-lines.pdf2sc.json");

fn plate() -> Vec<u8> {
    let path = "/../../tests/drawings/01-plate.pdf";
    std::fs::read(format!("{}{path}", env!("CARGO_MANIFEST_DIR"))).expect("the drawing")
}

/// 130 x 80, a hole of 32 and four of 9: the sizes on the sheet.
fn volume(thick: f64) -> f64 {
    thick * (130.0 * 80.0 - FRAC_PI_4 * (32.0 * 32.0 + 4.0 * 9.0 * 9.0))
}

fn built(typed: Answers) -> Built {
    let drawing = Drawing::open(plate()).expect("a PDF");
    let page = drawing.read(0).expect("a page");
    let source = Source {
        name: "x.pdf",
        sha256: &"a".repeat(64),
        pages: 1,
    };
    let sizes = page.sizes().map_err(|e| e.to_string()).expect("its sizes");
    let read = read(&page, &sizes, &source, None)
        .map_err(|w| w.rule)
        .expect("read");
    let read = answered(read, typed, &[]).map_err(|w| w.rule);
    part(read.expect("enough")).expect("a part")
}

fn opened(want: Want, host: &mut StandIn) -> (Value, String, Vec<String>) {
    let Opened { design, report } = open(plate(), "x.pdf", want, host).expect("opened");
    said(&design, &report)
}

fn said(design: &str, report: &Value) -> (Value, String, Vec<String>) {
    let summary = report["summary"].as_str().expect("a line").to_string();
    let rows = report["items"].as_array().expect("rows").iter();
    let rows = rows.filter_map(|i| i["title"].as_str().map(String::from));
    let design = serde_json::from_str(design).expect("JSON");
    // SolidCraft opens no design with a longer first line.
    assert!(summary.chars().count() <= 240, "{summary}");
    (design, summary, rows.collect())
}

fn typed(thickness: Option<f64>, middle: bool) -> Want {
    let answers = Answers { thickness, middle };
    Want { answers, ..MODEL }
}

#[test]
fn both_answers_give_the_plate() {
    let want = typed(Some(THICK), true);
    let built = built(want.answers);
    let got = built.solid.volume();
    assert!((got / volume(THICK) - 1.0).abs() < 1e-3, "{got}");
    let (design, summary, rows) = opened(want, &mut StandIn::new(&built.solid));
    assert!(summary.starts_with("The part is built"), "{summary}");
    assert_eq!(design["canvases"][0]["name"], NAME);
    assert_eq!(design["canvases"][0]["visible"], false);
    let params = design["params"].as_array().expect("parameters");
    let thick = params.iter().filter(|p| p["name"] == "thickness");
    assert_eq!(thick.count(), 1, "{params:#?}");
    // One view cannot show how deep a hole is: nobody said it, so it is asked.
    let asks = |r: &&String| r.contains("does it go through?");
    assert!(rows.iter().any(|r| asks(&r)), "{rows:#?}");
}

#[test]
fn a_missing_answer_is_named_with_what_to_do() {
    let mut host = StandIn::new(&built(typed(Some(THICK), true).answers).solid);
    let ways = [
        (typed(None, false), "type its thickness, and tick"),
        (typed(None, true), "type its thickness, and tick"),
        (typed(Some(THICK), false), "tick \"In the middle\""),
    ];
    for (want, next) in ways {
        let (design, summary, rows) = opened(want, &mut host);
        assert!(summary.contains(next), "{want:?}: {summary}");
        assert!(rows[0].starts_with("No part: "), "{rows:#?}");
        assert_eq!(design["canvases"][0]["visible"], true);
        assert_eq!(design["params"], serde_json::json!([]));
    }
}

/// Its side view says how thick it is. What was typed does not win silently, and is not dropped silently.
#[test]
fn a_thickness_that_is_not_needed_is_said() {
    let bytes = crate::tests::sheet();
    let mut host = StandIn::new(&crate::tests::built_from(bytes.clone()).solid);
    let want = typed(Some(25.4), false);
    let Opened { design, report } = open(bytes, "x.pdf", want, &mut host).expect("opened");
    let (_, summary, rows) = said(&design, &report);
    assert!(summary.starts_with("The part is built"), "{summary}");
    let row = "The thickness that you typed, 1 in, was not used";
    assert!(rows.iter().any(|r| r == row), "{rows:#?}");
}

#[test]
fn a_saved_file_gives_the_part_without_a_sheet() {
    let sizes = pdf2sc_plugin::file::read(FILE).expect("a file");
    let read = crate::sizes::Read {
        file: sizes,
        doubts: Default::default(),
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
    };
    let built = part(read).map_err(|w| w.rule).expect("a part");
    let mut host = StandIn::new(&built.solid);
    let out = saved::open(FILE, "{}", &mut host).expect("opened");
    let (design, summary, _) = said(&out.design, &out.report);
    assert!(
        summary.starts_with("The part is built from the saved sizes."),
        "{summary}"
    );
    assert_eq!(design["canvases"], serde_json::json!([]));
    assert_eq!(design["features"][1]["operation"], "new_body");
}

#[test]
fn a_file_that_is_not_ours_or_a_wrong_view_is_refused_in_words() {
    let mut host = StandIn::new(&built(typed(Some(THICK), true).answers).solid);
    let mut why = |bytes: &[u8], options: &str| {
        let out = saved::open(bytes, options, &mut host).map(|_| ());
        out.expect_err("refused")
    };
    assert!(!why(b"{\"a\": 1}", "{}").is_empty());
    assert!(!why(b"no JSON", "{}").is_empty());
    assert!(why(FILE, r#"{"views": "front"}"#).contains("only the numbers"));
}

/// A part that cannot be built from a saved file: the sizes are there, for the person to draw with.
#[test]
fn a_saved_file_without_a_part_keeps_its_sizes() {
    let mut host = StandIn::new(&built(typed(Some(THICK), true).answers).solid);
    let out = saved::open(FILE, r#"{"views": "9"}"#, &mut host).expect("opened");
    let (design, summary, rows) = said(&out.design, &out.report);
    assert!(summary.starts_with("There is no part yet, but its sizes"));
    assert!(summary.ends_with("open this file again, and type which views to use."));
    assert!(design["params"].as_array().is_some_and(|p| !p.is_empty()));
    let list = |r: &String| r.contains("on the sheet are ");
    assert!(rows.iter().any(list), "{rows:#?}");
    assert!(rows[0].starts_with("No part: "), "{rows:#?}");
}
