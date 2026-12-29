//! A plate with a table of holes, from the PDF to the part (#201): a made-up sheet, whose holes are drawn thinner than its outline and
//! measured from its two axes. Original code.

use crate::answers::{Answers, answered};
use crate::answers_tests::said;
use crate::both_tests::common::holes::{HEADS, ROWS, Row, sheet};
use crate::holes::OFF;
use crate::part::{Built, part};
use crate::sizes::{Source, read};
use crate::tests::{MODEL, StandIn};
use crate::{Opened, Want, open};
use pdf2sc_reader::Drawing;
use std::f64::consts::FRAC_PI_4;

const FACE: f64 = 120.0 * 80.0 - FRAC_PI_4 * 2.0 * (10.0 * 10.0 + 8.0 * 8.0);
const ANSWERS: Answers = Answers {
    thickness: Some(5.0),
    plate: true,
    ..MODEL.answers
};

/// The part, or why there is none.
fn built(rows: &[Row]) -> Result<Built, String> {
    let drawing = Drawing::open(sheet(HEADS, rows).bytes()).expect("a PDF");
    let page = drawing.read(0).expect("a page");
    let source = Source {
        name: "x.pdf",
        sha256: &"a".repeat(64),
        pages: 1,
    };
    let sizes = page.sizes().map_err(|e| e.to_string()).expect("its sizes");
    let read = read(&page, &sizes, &source, None).map_err(|w| w.rule)?;
    let read = answered(read, ANSWERS, &[]).1.map_err(|w| w.rule)?;
    part(read).map_err(|w| format!("{}: {}", w.rule, w.about))
}

/// The first line of the report and its rows.
fn reported(rows: &[Row], mut host: StandIn) -> (String, Vec<String>) {
    let want = Want {
        answers: ANSWERS,
        ..MODEL
    };
    let bytes = sheet(HEADS, rows).bytes();
    let Opened { design, report } = open(bytes, "x.pdf", want, &mut host).expect("opened");
    let (_, summary, rows) = said(&design, &report);
    (summary, rows)
}

#[test]
fn a_table_of_holes_makes_the_part_and_the_mark_of_its_origin_is_no_hole() {
    let part = built(&ROWS).expect("a part");
    let volume = part.solid.volume();
    assert!((volume / 5.0 / FACE - 1.0).abs() < 1e-3, "{volume}");
    let (summary, rows) = reported(&ROWS, StandIn::new(&part.solid));
    assert!(summary.starts_with("The part is built"), "{summary}");
    let mark = "Assumed: the small circle at \"REF (0,0)\" is no hole";
    assert!(rows.iter().any(|r| r == mark), "{rows:#?}");
}

#[test]
fn a_row_that_fits_no_circle_makes_no_part_and_is_named() {
    let mut wrong = ROWS;
    wrong[1][1] = "58";
    assert_eq!(built(&wrong).err().as_deref(), Some(OFF));
    let (summary, rows) = reported(&wrong, StandIn::default());
    assert!(summary.starts_with("There is no part yet"), "{summary}");
    let mut all = include_str!("reasons.txt").lines();
    let why = all.find(|r| r.starts_with(OFF)).expect("a reason");
    let why = why.split(" | ").nth(1).expect("in words");
    assert!(rows[0].contains(why), "{rows:#?}");
}
