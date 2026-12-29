//! A line that nobody sees is not read, one that is seen in part ends where it is cut, and what is not certain is counted
//! (#166). The size of the sheet is that of the paper. Original code.

mod common;

use common::{Sheet, stream, text, texts, with};
use pdf2sc_reader::{Page, Refusal};

const LOOKS: &str = "/Properties << /On 5 0 R /Off 6 0 R /Rule << /Type /OCMD /OCGs [5 0 R] >> >> \
    /ExtGState << /Clear << /ca 0 /CA 0 >> /Mask << /SMask << /Type /Mask /S /Luminosity /G 7 0 R >> >> \
    /None << /SMask /None >> >> /XObject << /Group 8 0 R >>";

/// A page with the line from (10, 10) to (200, 10), and this.
fn read(content: &str) -> Page {
    let mut sheet = with(content);
    sheet.resources = LOOKS;
    let form = "/Type /XObject /Subtype /Form /BBox [0 0 600 400] /Group << /S /Transparency /CS /DeviceGray >>";
    sheet.more.push(stream(form, ""));
    let inside = format!("10 50 m 200 50 l S {}", text("2.362", 100.0, 200.0));
    sheet.more.push(stream(
        &format!("{form} /Resources << /Font << /F1 4 0 R >> >>"),
        &inside,
    ));
    sheet.read().expect("a drawing")
}

fn ends(page: &Page) -> Vec<[f64; 4]> {
    let round = |n: f64| (n * 10.0).round() / 10.0;
    page.lines
        .iter()
        .map(|([a, b], _)| [a[0], a[1], b[0], b[1]].map(round))
        .collect()
}

/// The line that each page has. The page is 400 high, and y runs down.
const FIRST: [f64; 4] = [10.0, 390.0, 200.0, 390.0];

#[test]
fn a_text_under_a_soft_mask_is_unsure() {
    let size = text("2.362", 100.0, 200.0);
    let page = read(&format!("q /Mask gs {size} Q {}", text("60", 300.0, 200.0)));
    assert_eq!(texts(&page), [("2.362", true), ("60", false)]);
    let page = read("q /Mask gs /Group Do Q");
    assert_eq!(texts(&page), [("2.362", true)], "in a group");
    let page = read(&format!("q /Mask gs /None gs {size} Q"));
    assert_eq!(texts(&page), [("2.362", false)], "none");
}

#[test]
fn a_line_that_nobody_sees_is_not_read() {
    let line = "10 50 m 200 50 l S";
    for (how, content) in [
        ("without paint", format!("q /Clear gs {line} Q")),
        ("a group without paint", "q /Clear gs /Group Do Q".into()),
        (
            "outside of its clip path",
            format!("q 300 300 50 50 re W n {line} Q"),
        ),
        ("below the page", "10 -900 m 200 -900 l S".into()),
        ("beside the page", "700 10 m 900 300 l S".into()),
        ("on a layer that is off", format!("/OC /Off BDC {line} EMC")),
        ("a thin box below the page", "10 -900 190 0.5 re f".into()),
        (
            "a shape beside the page",
            "700 20 m 750 20 l 720 60 l f".into(),
        ),
        (
            "a shape without paint",
            "q /Clear gs 20 20 50 50 re B Q".into(),
        ),
        (
            "a round beside the page",
            "700 100 m 700 150 800 150 800 100 c S".into(),
        ),
    ] {
        let page = read(&content);
        assert_eq!(ends(&page), [FIRST], "{how}");
        assert_eq!(
            (page.arcs.len(), page.fills.len(), page.unsure),
            (0, 0, 0),
            "{how}"
        );
    }
}

#[test]
fn a_line_ends_where_it_is_cut() {
    let page = read("q 50 40 100 20 re W n 0 w 10 50 m 200 50 l S Q 500 50 m 900 50 l S");
    let cut = [[50.0, 350.0, 150.0, 350.0], [500.0, 350.0, 600.5, 350.0]];
    assert_eq!(ends(&page), [FIRST, cut[0], cut[1]]);
    // The frame of a sheet often stands on its edge.
    let page = read("0 0 600 400 re S");
    assert_eq!(page.lines.len(), 5);
}

#[test]
fn a_line_that_may_be_hidden_is_counted() {
    assert_eq!(read("10 50 m 200 50 l S").unsure, 0);
    for (how, content) in [
        ("a soft mask", "q /Mask gs 10 50 m 200 50 l S Q"),
        ("a group under a soft mask", "q /Mask gs /Group Do Q"),
        (
            "a layer with a rule",
            "/OC /Rule BDC 10 50 m 200 50 l S EMC",
        ),
    ] {
        let page = read(content);
        assert_eq!((page.lines.len(), page.unsure), (2, 1), "{how}");
    }
}

#[test]
fn a_line_to_no_place_is_left_out_and_counted() {
    let far = format!("10 50 m 1{} 50 l S", "0".repeat(60));
    let page = read(&far);
    assert_eq!(ends(&page), [FIRST]);
    assert_eq!(page.unsure, 1);
}

#[test]
fn hidden_lines_count_for_the_limit_too() {
    let lines: String = (0..60_001)
        .map(|i| format!("0 -{i} m 9 -{i} l S\n"))
        .collect();
    assert_eq!(with(&lines).read().err(), Some(Refusal::TooMuch));
}

#[test]
fn letters_that_are_too_small_are_counted_as_unseen() {
    let page = read("BT /F1 0.1 Tf 1 0 0 1 100 200 Tm (60) Tj ET");
    assert_eq!((page.texts.len(), page.unseen), (0, 2));
}

fn with_unit(unit: &'static str, box_: &'static str) -> Result<Page, Refusal> {
    let round = "2 w 300 200 m 300 227.6 277.6 250 250 250 c 222.4 250 200 227.6 200 200 c S";
    Sheet {
        page: unit,
        box_,
        ..with(&format!(
            "{} {round} 100 100 20 20 re f",
            text("60", 100.0, 200.0)
        ))
    }
    .read()
}

#[test]
fn the_unit_of_the_page_makes_all_of_it_larger() {
    let one = with_unit("", "0 0 600 400").expect("a drawing");
    let ten = with_unit("/UserUnit 10", "0 0 600 400").expect("a drawing");
    assert_eq!((one.width, one.height), (600.0, 400.0));
    assert_eq!((ten.width, ten.height), (6000.0, 4000.0));
    assert_eq!(ends(&ten)[0], FIRST.map(|n| n * 10.0));
    let near = |a: f64, b: f64| assert!((a * 10.0 - b).abs() < 0.01, "{a} and {b}");
    let (s, t) = (&one.texts[0], &ten.texts[0]);
    near(s.at[0], t.at[0]);
    near(s.at[1], t.at[1]);
    near(s.width, t.width);
    near(s.height, t.height);
    let ((a, thin), (b, thick)) = (&one.arcs[0], &ten.arcs[0]);
    near(a.centre[0], b.centre[0]);
    near(a.radius, b.radius);
    near(a.from / 10.0, b.from);
    near(thin.width, thick.width);
    near(one.fills[0][0][0], ten.fills[0][0][0]);
}

#[test]
fn a_unit_that_makes_no_sheet_is_refused() {
    for unit in [
        "/UserUnit 0",
        "/UserUnit -1",
        "/UserUnit (ten)",
        "/UserUnit 200",
    ] {
        assert_eq!(
            with_unit(unit, "0 0 600 400").err(),
            Some(Refusal::PageSize),
            "{unit}"
        );
    }
}
