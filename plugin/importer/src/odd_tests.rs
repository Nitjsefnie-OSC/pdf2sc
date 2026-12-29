//! "Build it though one line does not fit" as the person ticks it, or does not (#201), on made-up angles whose view from above has one line that
//! does not fit the front view.
//! Provenance: original code.

use crate::answers::{Answers, answered};
use crate::answers_tests::common::sheet::{Drawing, angle};
use crate::answers_tests::said;
use crate::part::{Built, ODD, Why, part};
use crate::sizes::Read;
use crate::tests::StandIn;
use pdf2sc_plugin::file::read;

fn made(d: &Drawing, despite: bool) -> Result<Built, Why> {
    let mut file = d.file();
    for size in file["dimensions"].as_array_mut().expect("sizes") {
        size["confirmed"] = true.into();
    }
    let mut file = read(file.to_string().as_bytes()).expect("a file");
    file.unread = Some(Vec::new());
    let read = Read {
        file,
        doubts: Default::default(),
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
    };
    let typed = Answers {
        despite,
        ..Answers::default()
    };
    answered(read, typed, &[]).1.and_then(part)
}

const VOLUME: f64 = (60.0 * 6.0 + 34.0 * 6.0) * 30.0;

/// The sizes that say what does not fit, as the report calls them.
fn asked(built: &Built) -> Vec<String> {
    let all = built.params.checks.iter().map(|c| c.row());
    all.filter(|c| c.ends_with("one line does not fit it. Is it right?"))
        .collect()
}

#[test]
fn a_line_too_many_is_named_and_only_a_yes_builds_the_part() {
    let d = angle(false, &[6.0], &[]);
    let why = made(&d, false).err().expect("a question");
    assert_eq!(why.rule, ODD);
    // The number is that of the sketch in the browser.
    let is = "View 2 (from above) has a line that no other view shows. It is 30 mm long, and 6 mm from the left end of the view.";
    assert_eq!(why.about, is);
    let built = made(&d, true).map_err(|w| w.about).expect("a part");
    assert!((built.solid.volume() / VOLUME - 1.0).abs() < 1e-6);
    assert!(
        built.odd.as_ref().is_some_and(|n| is.starts_with(n)),
        "{:?}",
        built.odd
    );
    assert_eq!(asked(&built).len(), 1, "{:?}", built.params.checks);
    assert!(asked(&built)[0].starts_with("Check 6 mm"));
}

#[test]
fn a_yes_changes_nothing_when_more_is_wrong_or_all_fits() {
    let two = made(&angle(false, &[6.0], &[6.0]), true);
    let why = two.err().expect("no part");
    assert_eq!(
        why.rule,
        "what its sizes make does not look like the drawing"
    );
    // A line of the part that the drawing lacks is no line that anybody could look at.
    let none = made(&angle(true, &[], &[34.0]), true)
        .err()
        .expect("no part");
    assert_ne!(none.rule, ODD);
    let good = made(&angle(true, &[6.0], &[34.0]), true);
    let good = good.map_err(|w| w.about).expect("a part");
    assert!(good.not.is_empty() && good.params.checks.is_empty());
}

/// SolidCraft can fill in the tick of the last drawing. So the line is the first thing to read, and a tick without use is said.
#[test]
fn the_line_is_the_first_row_and_a_tick_without_use_has_one() {
    let open = |d: &Drawing| {
        let mut file = d.file();
        for size in file["dimensions"].as_array_mut().expect("sizes") {
            size["confirmed"] = true.into();
        }
        let bytes = file.to_string().into_bytes();
        let solid = made(d, true).ok().map(|b| b.solid);
        let mut host = solid.as_ref().map(StandIn::new).unwrap_or_default();
        let out = crate::saved::open(&bytes, "{\"odd_line\": true}", &mut host).expect("opened");
        let items = out.report["items"].as_array().expect("rows").clone();
        (items, said(&out.design, &out.report).2)
    };
    let not_used = |rows: &[String]| {
        let row = "\"Build it though one line does not fit\" is ticked, and was not used";
        rows.iter().any(|r| r == row)
    };
    let (items, rows) = open(&angle(false, &[6.0], &[]));
    let first = [
        "One line does not fit the others: look at it first",
        "View 2 (from above) has a line that no other view shows",
        "It is 30 mm long, and 6 mm from the left end of the view",
    ];
    assert_eq!(rows[..3], first, "{rows:#?}");
    let behind = items[0]["message"].as_str().expect("a text");
    assert!(
        behind.contains("left over from another drawing"),
        "{behind}"
    );
    assert_eq!(items[0]["severity"], "dropped");
    assert!(!not_used(&rows), "{rows:#?}");
    // All fits, or more than one line is wrong.
    for d in [angle(true, &[6.0], &[34.0]), angle(false, &[6.0], &[6.0])] {
        let (_, rows) = open(&d);
        assert!(not_used(&rows), "{rows:#?}");
    }
}
