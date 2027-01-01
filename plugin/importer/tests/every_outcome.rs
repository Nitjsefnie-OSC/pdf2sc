//! What was closed, left out or doubted is said in every outcome, and no look at a sheet loses a view (#360). All sheets are made up.
//! Original code.

use pdf2sc_importer::compare::Host;
use pdf2sc_importer::{Want, open};
use serde_json::Value;

#[path = "../../../reader/tests/common/mod.rs"]
mod common;

use common::drawn::length;

/// It keeps the first design that it is asked to build: then there was a part.
#[derive(Default)]
struct Seen(bool);

impl Host for Seen {
    fn stage(&mut self, _: &str) -> Result<(), String> {
        self.0 = true;
        Err("nobody is here".into())
    }

    fn run(&mut self, _: &str, _: &Value) -> Result<Value, String> {
        Err("nobody is here".into())
    }
}

const BUILD: &str = "{}";
const STOP: &str = r#"{"if_missing":"Stop and tell me"}"#;
const GAP: &str = "Assumed: a view with a gap in its edges is one view";

struct Came {
    is_part: bool,
    views: usize,
    rows: Vec<String>,
}

fn came(bytes: Vec<u8>, name: &str, options: &str) -> Came {
    let mut host = Seen::default();
    let opened = open(bytes, name, Want::new(options), &mut host).expect("opened");
    let design: Value = serde_json::from_str(&opened.design).expect("JSON");
    let features = design["features"].as_array().expect("features");
    let names = features.iter().filter_map(|f| f["name"].as_str());
    let items = opened.report["items"].as_array().expect("items");
    let title = |i: &Value| i["title"].as_str().unwrap_or_default().to_string();
    Came {
        is_part: host.0,
        views: names.filter(|n| n.contains("iew ")).count(),
        rows: items.iter().map(title).collect(),
    }
}

fn picture(name: &str) -> Vec<u8> {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/made-pictures");
    std::fs::read(format!("{folder}/{name}")).expect("the picture")
}

/// The second look takes an edge of the hatched section for the line behind an arrow head. The first one has both views.
#[test]
fn a_hatched_section_on_a_picture_keeps_its_sketch() {
    let it = came(picture("hatched-0.png"), "x.png", BUILD);
    assert!(!it.is_part);
    assert_eq!(it.views, 2, "{:?}", it.rows);
}

/// Here it loses none of the three views, so its result is taken, and a row says what it left out of the edges.
#[test]
fn a_second_look_that_loses_no_view_counts() {
    let second = "Assumed: what stands outside of the views is no edge of the part";
    for (options, is_second) in [(BUILD, true), (STOP, false)] {
        let it = came(picture("bracket-slim-heads-3.png"), "x.png", options);
        assert!(!it.is_part);
        assert_eq!(it.views, 3, "{options}: {:?}", it.rows);
        let told = it.rows.iter().any(|r| r == second);
        assert_eq!(told, is_second, "{options}: {:?}", it.rows);
    }
}

/// Three views of a block of 80 x 40 x 20, two points for a mm. The long edges of the front view have a gap of 4 points. `long`: what
/// the size of its length says. Nothing else is open on the sheet.
fn in_pieces(long: &str) -> Vec<u8> {
    let views = "2 w 60 150 m 60 230 l S 220 150 m 220 230 l S\n\
        60 150 m 150 150 l S 154 150 m 220 150 l S 60 230 m 150 230 l S 154 230 m 220 230 l S\n\
        60 260 160 40 re S 300 150 40 80 re S 0.5 w\n";
    let sizes = length(long, 60.0, 335.0, 160.0) + &length("20", 300.0, 265.0, 40.0);
    let high = "60 150 m 26 150 l S 60 230 m 26 230 l S 30 150 m 30 230 l S\n\
        30 150 m 28.8 157 l 31.2 157 l f 30 230 m 28.8 223 l 31.2 223 l f\n";
    let words = common::text("40", 14.0, 187.0)
        + &common::text("ALL DIMENSIONS IN MM", 60.0, 60.0)
        + &common::text("THIRD ANGLE PROJECTION", 60.0, 40.0);
    common::with(&(views.to_string() + high + &sizes + &words)).bytes()
}

#[test]
fn a_closed_gap_is_a_part_to_check_or_a_question() {
    let build = came(in_pieces("80"), "x.pdf", BUILD);
    assert!(build.is_part, "{:?}", build.rows);
    let stop = came(in_pieces("80"), "x.pdf", STOP);
    assert!(!stop.is_part, "a closed gap is a guess");
    let why = "No part: one view has a gap in its edges.";
    assert!(stop.rows.iter().any(|r| r == why), "{:?}", stop.rows);
    assert!(stop.rows.iter().any(|r| r == GAP), "{:?}", stop.rows);
    assert_eq!(stop.views, 3);
}

/// The view is shorter than its size says: the gap is the place to look at.
#[test]
fn a_closed_gap_is_said_without_a_part_too() {
    for options in [BUILD, STOP] {
        let it = came(in_pieces("140"), "x.pdf", options);
        assert!(!it.is_part, "{options}");
        assert!(it.rows.iter().any(|r| r == GAP), "{options}: {:?}", it.rows);
        assert_eq!(it.views, 3, "{options}");
    }
}
