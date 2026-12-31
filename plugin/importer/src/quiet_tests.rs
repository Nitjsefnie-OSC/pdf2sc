//! A red row is about the part (#358): what is known for a sign of the sheet has none, and a line or a shape that nobody can place has
//! one, also when it looks like a sign or stands beside one. Original code.

use crate::open;
use crate::said_tests::{onto, text};
use crate::tests::{MODEL, StandIn, built_from, sheet};

/// The red rows of the shop sheet with this on it.
fn red(more: &str) -> Vec<String> {
    let bytes = onto(sheet(), more);
    let mut host = StandIn::new(&built_from(bytes.clone()).solid);
    let report = open(bytes, "x.pdf", MODEL, &mut host)
        .expect("opened")
        .report;
    let items = report["items"].as_array().expect("items").iter();
    let red = items.filter(|i| i["severity"] == "dropped");
    red.map(|i| i["title"].as_str().expect("words").to_string())
        .collect()
}

/// Thin lines from each place to the next one, on the paper: from below.
fn path(corners: &[[f64; 2]], end: &str) -> String {
    let mut out = "\n0.5 w [] 0 d".to_string();
    for (i, [x, y]) in corners.iter().enumerate() {
        out += &format!(" {x} {y} {}", if i == 0 { "m" } else { "l" });
    }
    format!("{out} {end}")
}

fn boxed([x0, y0, x1, y1]: [f64; 4]) -> String {
    path(&[[x0, y0], [x1, y0], [x1, y1], [x0, y1]], "s")
}

const EDGE: &str = "Compare 1 line beside the views: is it an edge of the part?";
const VIEW: &str = "Compare 1 closed shape beside the views: is it a view of the part?";

#[test]
fn a_sign_of_the_sheet_has_no_red_row() {
    assert!(red("").is_empty(), "{:#?}", red(""));
    let stamp = text("CHECKED", 0) + &boxed([36.0, 76.0, 80.0, 90.0]);
    assert!(red(&stamp).is_empty(), "{:#?}", red(&stamp));
    let letter = text("B", 0);
    let revision = letter + &path(&[[32.0, 77.0], [53.0, 77.0], [42.5, 95.2]], "s");
    assert!(red(&revision).is_empty(), "{:#?}", red(&revision));
}

/// The hard line of the issue: what was not used stays to be seen.
#[test]
fn a_loose_edge_and_another_view_stay_red() {
    let edge = path(&[[40.0, 50.0], [90.0, 50.0]], "S");
    assert_eq!(red(&edge), [EDGE]);
    let view = boxed([40.0, 40.0, 90.0, 90.0]);
    assert_eq!(red(&view), [VIEW]);
    let both = red(&(edge + &boxed([40.0, 60.0, 90.0, 95.0])));
    assert_eq!(both, [VIEW, EDGE]);
}

/// A sign takes nothing with it that only stands beside it or looks like it.
#[test]
fn what_looks_like_a_sign_stays_red() {
    let stamp = text("CHECKED", 0) + &boxed([36.0, 76.0, 80.0, 90.0]);
    let edge = path(&[[40.0, 50.0], [90.0, 50.0]], "S");
    assert_eq!(red(&(stamp.clone() + &edge)), [EDGE]);
    let view = boxed([36.0, 36.0, 86.0, 66.0]);
    assert_eq!(red(&(stamp + &view)), [VIEW]);
    let words_in_a_view = text("CHECKED", 0) + &boxed([36.0, 50.0, 100.0, 110.0]);
    assert_eq!(red(&words_in_a_view), [VIEW]);
    let wedge = text("B", 0) + &path(&[[36.0, 77.0], [86.0, 77.0], [36.0, 92.0]], "s");
    assert_eq!(red(&wedge), [VIEW]);
}

/// The name of the part begins with CHECK, and the first line says why.
#[test]
fn the_first_line_says_why_the_name_says_check() {
    let read = crate::unit_tests::read_in("forms-fractions", None).expect("read");
    let made = crate::tried::tried(read, crate::tried::Answers::default(), &[]).1;
    let mut made = made.expect("tried");
    assert_eq!(made.guesses.why(&made.built, None), None);
    made.built.can_be_edge = true;
    let why = made.guesses.why(&made.built, None).expect("a reason");
    assert_eq!(why, "a line inside of a view can be an edge that it lacks");
    made.guesses.lacks = true;
    let why = made.guesses.why(&made.built, None).expect("a reason");
    assert!(why.ends_with(", and more below"), "{why}");
    let mut report = crate::report::Report::of_a_file();
    report.part(&made);
    let line = report.json()["summary"].to_string();
    let is = "The part is built, but check it: a text asks for a shape that it does not have";
    assert!(line.contains(is), "{line}");
    // What was assumed about the whole sheet is said in the words of its row.
    let mut read = crate::unit_tests::read_in("forms-fractions", None).expect("read");
    crate::one_pen::mark(&mut read, 3);
    let made = crate::tried::tried(read, crate::tried::Answers::default(), &[]).1;
    let made = made.expect("tried");
    let mut report = crate::report::Report::of_a_file();
    report.part(&made);
    let line = report.json()["summary"].to_string();
    let is = "check it. Assumed: the lines that end with an arrow are no edges of the part.";
    assert!(line.contains(is), "{line}");
}
