//! Letters that nobody has read are told in the report (#50): in its first row beside a part, and right below the reason without one.
//! The sheets are those of tests/unit/make.py. Original code.

use crate::part::part;
use crate::tests::{MODEL, StandIn};
use crate::unit_tests::{read_in, sheet};
use crate::{Then, Want, open};
use serde_json::Value;

const TOLD: &str = "Not read: letters drawn as lines, in ";
const SAID: &str = " Letters that are drawn as lines were not read. Next: ";

/// The first line of the report, and its rows.
fn report(name: &str, then: Then) -> (String, Vec<String>) {
    let plate = part(read_in("forms-note-as-lines", None).expect("read"));
    let mut host = StandIn::new(&plate.expect("a part").solid);
    let want = Want { then, ..MODEL };
    let opened = open(sheet(name), "x.pdf", want, &mut host).expect("opened");
    let items = opened.report["items"].as_array().expect("rows").clone();
    let title = |i: &Value| i["title"].as_str().expect("a row").to_string();
    let line = opened.report["summary"].as_str().expect("a line");
    assert!(line.chars().count() <= 240, "{line}");
    (line.into(), items.iter().map(title).collect())
}

#[test]
fn a_drawn_note_is_told_before_all_else() {
    for then in [Then::Model, Then::Review] {
        let (line, rows) = report("forms-note-as-lines", then);
        assert!(line.contains(SAID), "{line}");
        let there = rows.iter().filter(|r| r.starts_with(TOLD)).count();
        assert!(rows[0].starts_with(TOLD) && there == 1, "{rows:#?}");
        assert!(!rows.iter().any(|r| r.starts_with("No part")), "{rows:#?}");
    }
}

#[test]
fn drawn_numbers_are_told_below_the_reason() {
    let (line, rows) = report("one-size-among-lines", Then::Model);
    assert!(line.contains(SAID), "{line}");
    assert!(rows[0].starts_with("No part: "), "{rows:#?}");
    assert!(rows[1].starts_with(TOLD), "{rows:#?}");
}

/// Where the reason itself says it, and on a sheet without such letters, no row does.
#[test]
fn it_is_told_once_and_only_where_it_is_so() {
    for name in ["letters-as-lines", "letters-as-shapes", "mm-by-title"] {
        let (line, rows) = report(name, Then::Model);
        assert!(!line.contains(SAID), "{line}");
        assert!(!rows.iter().any(|r| r.starts_with(TOLD)), "{rows:#?}");
    }
}
