//! What stands on the sheet and is not in the part is in the report, with the part and with "Review first": the shop sheet with
//! one text or line more. With SolidCraft itself: ci/test_import.py. Original code.

use crate::report::ROW;
use crate::tests::{StandIn, built_from, sheet};
use crate::{Want, open};
use serde_json::Value;

/// The shop sheet with more on it. Its content is the last object of the file, and not compressed.
fn with(more: &str) -> Vec<u8> {
    // WinAnsi: these signs are one byte each.
    let more: Vec<u8> = more.chars().map(|c| c as u8).collect();
    let old = sheet();
    let find = |what: &[u8]| old.windows(what.len()).rposition(|w| w == what);
    let begin = find(b"/Length ").expect("a length") + 8;
    let end = begin
        + old[begin..]
            .iter()
            .position(|c| *c == b' ')
            .expect("its end");
    let long: usize = String::from_utf8_lossy(&old[begin..end])
        .parse()
        .expect("a number");
    let stop = find(b"\nendstream").expect("the end of the content");
    let table = find(b"xref\n0 ").expect("a table");
    let (long, at) = (long + more.len(), table + more.len());
    let tail = String::from_utf8_lossy(&old[table..]).into_owned();
    let start = tail.find("startxref").expect("its place");
    [
        &old[..begin],
        long.to_string().as_bytes(),
        &old[end..stop],
        more.as_slice(),
        &old[stop..table],
        &tail.as_bytes()[..start],
        format!("startxref\n{at}\n%%EOF\n").as_bytes(),
    ]
    .concat()
}

/// A text in an empty corner of the sheet, `row` lines down.
fn text(words: &str, row: u32) -> String {
    format!(
        "\nBT /F1 8 Tf 1 0 0 1 40 {} Tm ({words}) Tj ET",
        80 - 14 * row
    )
}

/// What the report says, as [code, row], with the part and without one.
fn reports(more: &str) -> [(String, Vec<[String; 2]>); 2] {
    let bytes = with(more);
    [Want::Model, Want::Review].map(|want| {
        let mut host = StandIn::new(&built_from(bytes.clone()).solid);
        let report = open(bytes.clone(), "x.pdf", want, &mut host)
            .expect("opened")
            .report;
        let word = |v: &Value| v.as_str().expect("words").to_string();
        let items = report["items"].as_array().expect("items");
        let items = items.iter().map(|i| [word(&i["code"]), word(&i["title"])]);
        let summary = word(&report["summary"]);
        let is_built = summary.starts_with("The part is built");
        assert_eq!(is_built, want == Want::Model, "{summary}");
        (summary, items.collect())
    })
}

/// Both reports say this under this code, and their first line sends the person there.
fn is_said(more: &str, code: &str, words: &[&str]) {
    for (summary, items) in reports(more) {
        assert!(summary.contains("Next: check the points below"));
        assert!(items.iter().all(|i| i[1].chars().count() <= ROW));
        let rows = items.iter().filter(|i| i[0] == code);
        let rows: Vec<&str> = rows.map(|i| i[1].as_str()).collect();
        let all = rows.join(" ").replace(" \u{2026} \u{2026}", "");
        assert!(!rows.is_empty(), "no {code}: {items:#?}");
        for w in words {
            assert!(all.contains(w), "{w}: {all}");
        }
    }
}

#[test]
fn a_note_that_is_not_built_is_said() {
    let note = "BREAK ALL EDGES 1 X 45°";
    is_said(&text(note, 0), "notes", &[note]);
}

#[test]
fn an_open_general_tolerance_is_said_with_its_reason() {
    let two = text("GENERAL TOLERANCE ±.01", 0) + &text("GENERAL TOLERANCE ±.02", 2);
    is_said(&two, "general", &["±.01", "the sheet has several"]);
    let except = "UNLESS OTHERWISE SPECIFIED TOLERANCES ±.01 EXCEPT HOLES";
    is_said(&text(except, 0), "general", &["EXCEPT HOLES"]);
    is_said(
        &text("TOLERANCES: SEE NOTE 3", 0),
        "general",
        &["SEE NOTE 3"],
    );
}

#[test]
fn a_loose_tolerance_is_said() {
    is_said(
        &text("±.005", 0),
        "tolerances",
        &["±.005", "which size is it for?"],
    );
}

#[test]
fn a_dimension_line_without_a_number_is_said() {
    let head = |x: f64, way: f64| {
        let back = x + 9.0 * way;
        format!("\n{x} 80 m {back} 81.5 l {back} 78.5 l h f")
    };
    let line = format!(
        "\n0.25 w [] 0 d 60 80 m 204 80 l S 60 60 m 60 84 l S 204 60 m 204 84 l S{}{}",
        head(60.0, 1.0),
        head(204.0, -1.0)
    );
    // 144 points at 1:1.
    is_said(
        &line,
        "no_number",
        &["A size may be missing: a line of 2.00 inch has no number"],
    );
}

#[test]
fn a_text_that_nobody_sees_is_said() {
    let more = format!("\nq 3 Tr{} Q", text("Ø.20 THRU", 0));
    is_said(&more, "unseen", &["1 text that nobody can see"]);
}

/// Nothing is said of a sheet that does not have it.
#[test]
fn only_what_is_there_is_said() {
    for (_, items) in reports("") {
        for code in ["general", "tolerances", "no_number", "unseen", "marks"] {
            assert!(items.iter().all(|i| i[0] != code), "{items:#?}");
        }
    }
}

/// A chamfer at no edge is no parameter, and the person who reviews the sizes is told.
#[test]
fn a_note_that_is_no_parameter_is_said_in_the_review() {
    let mut host = StandIn::new(&built_from(sheet()).solid);
    let bytes = with(&text("2 X 45°", 0));
    let report = open(bytes, "x.pdf", Want::Review, &mut host)
        .expect("opened")
        .report;
    let items = report["items"].as_array().expect("items");
    let left = items.iter().find(|i| i["code"] == "left");
    let left = left.unwrap_or_else(|| panic!("{report:#}"));
    assert_eq!(left["title"], "The note \"2 X 45°\"");
}

/// What is never a part of the shape has no row. What can be has one: the angle of 70° stands on the sheet, and lines that belong
/// to nothing.
#[test]
fn only_what_can_matter_has_a_row() {
    let [(_, items), _] = reports("");
    let rows: Vec<&str> = items.iter().map(|i| i[1].as_str()).collect();
    for idle in ["\"SECTION A-A\"", "SCRIPT", "of the sheet", "small marks"] {
        let named = rows
            .iter()
            .any(|r| !r.starts_with("Check ") && r.contains(idle));
        assert!(!named, "{idle}: {rows:#?}");
    }
    let says = |row: &str| assert!(rows.iter().any(|r| r.starts_with(row)), "{row}: {rows:#?}");
    says("The size \"70°\": ");
    says("7 lines beside the views: ");
    says("1 line inside of the front view: ");
    says("1.750 in, which the drawing has for reference only");
    says("Check R.25 in: how many places have it? (TYP)");
    says("Assumed: R.25 in counts for 2 equal rounds");
}
