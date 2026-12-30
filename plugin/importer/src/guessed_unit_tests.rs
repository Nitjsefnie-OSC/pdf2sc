//! A unit that nothing but the way of writing numbers says (#188): a part with that guess marked, or none for who wants to be told. What
//! can mislead stays a question. The sheets are those of tests/unit. Original code.

use crate::not_to_scale::part;
use crate::points::ROW;
use crate::tests::{MODEL, StandIn, only_views};
use crate::tried::{Answers, Doubt};
use crate::unit_tests::{read_in, sheet};
use crate::{Want, open};
use pdf2sc_reader::sizes::Unit;
use serde_json::Value;

/// The design and the report, when the person wants this on a doubt.
fn opened(name: &str, doubt: Doubt) -> (Value, Value) {
    let like = read_in("one-sign", None).unwrap_or_else(|w| panic!("{}", w.rule));
    let like = read_in(name, None).unwrap_or(like);
    let mut host = StandIn::new(&part(like).unwrap_or_else(|w| panic!("{}", w.rule)).solid);
    let answers = Answers {
        doubt,
        ..Answers::default()
    };
    let want = Want { answers, ..MODEL };
    let all = open(sheet(name), "x.pdf", want, &mut host).expect("opened");
    let design = serde_json::from_str(&all.design).expect("JSON");
    (design, all.report)
}

fn rows(report: &Value) -> Vec<&str> {
    let items = report["items"].as_array().expect("items");
    items.iter().filter_map(|i| i["title"].as_str()).collect()
}

#[test]
fn numbers_that_show_their_unit_give_a_part_that_says_it_is_a_guess() {
    for (name, unit) in [
        ("one-sign", "mm"),
        ("inch-one-text-twice", "inches"),
        ("inch-weak-sign-at-its-scale", "inches"),
    ] {
        let (design, report) = opened(name, Doubt::Build);
        let title = design["name"].as_str().expect("a title");
        assert!(title.starts_with("CHECK: "), "{name}: {title}");
        let line = report["summary"].as_str().expect("a line");
        let said = format!("Built, but its unit is not named: it is taken as {unit}. Next: ");
        assert!(line.starts_with(&said), "{name}: {line}");
        let row = format!("Guess: the unit is {unit}, by the way its numbers are written");
        assert!(row.chars().count() <= ROW, "{row}");
        assert!(rows(&report).contains(&row.as_str()), "{name}: {report}");
        assert_eq!(design["text_params"][0]["text"], unit, "{name}");
    }
}

#[test]
fn who_wants_to_be_told_gets_no_part_from_one_sign() {
    for name in [
        "one-sign",
        "inch-one-text-twice",
        "inch-weak-sign-at-its-scale",
    ] {
        let (_, report) = opened(name, Doubt::Stop);
        let first = rows(&report)[0].to_string();
        let said = "No part: it does not say if it is in mm or in inches.";
        assert_eq!(first, said, "{name}");
    }
}

/// Each of these has signs for both units, and some point to the wrong one.
#[test]
fn what_can_mislead_is_still_asked() {
    for name in [
        "mm-numbers-usual-inch-lines",
        "mm-numbers-inch-tolerance",
        "mm-title-inch-tolerance",
        "inch-numbers-mm-lines",
    ] {
        let (_, report) = opened(name, Doubt::Build);
        let first = rows(&report)[0].to_string();
        assert!(
            first.starts_with("No part: its signs for mm"),
            "{name}: {first}"
        );
    }
}

/// Points 2, 3 and 6 of docs/decisions/311-sheet-facts.md: too little says the unit, or nothing, or two units are named.
#[test]
fn a_sheet_that_does_not_say_its_unit_gives_a_part_and_asks_for_the_unit_first() {
    let named = "its unit is not named: it is taken as";
    for (name, line, row) in [
        (
            "no-sign",
            format!("{named} mm."),
            "the unit is mm, by the way its numbers are written",
        ),
        (
            "no-sign-at-all",
            format!("{named} mm."),
            "the unit is mm. Nothing on the drawing says it",
        ),
        (
            "inch-zeros-at-the-end",
            format!("{named} inches."),
            "the unit is inches, by the way its numbers are written",
        ),
        (
            "inch-weak-sign",
            format!("{named} inches."),
            "the unit is inches, and too little on the sheet says so",
        ),
        (
            "mm-numbers-inch-thread",
            format!("{named} mm."),
            "the unit is mm, but a thread or a drill is in inches",
        ),
        (
            "both-named",
            "it names mm and inches: it is taken as mm.".into(),
            "the unit is mm, but the sheet names inches too",
        ),
    ] {
        let (design, report) = opened(name, Doubt::Build);
        let title = design["name"].as_str().expect("a title");
        assert!(title.starts_with("CHECK: "), "{name}: {title}");
        let first = report["summary"].as_str().expect("a line");
        assert!(
            first.starts_with(&format!("Built, but {line}")),
            "{name}: {first}"
        );
        let row = format!("Guess: {row}");
        assert!(row.chars().count() <= ROW, "{row}");
        assert!(
            rows(&report)[..3].contains(&row.as_str()),
            "{name}: {report}"
        );
        // "Stop and tell me" gives none.
        let (_, report) = opened(name, Doubt::Stop);
        assert!(
            rows(&report)[0].starts_with("No part: it"),
            "{name}: {report}"
        );
    }
}

/// Without a part each sketch says that its size is to be checked, and the report asks for the unit in one row: when nothing says
/// the unit, when it is only likely by its signs, and when the person's choice is not what the drawing says.
#[test]
fn no_sketch_is_sure_while_the_unit_is_not_known() {
    let (inch, mm) = (Some(Unit::Inch), Some(Unit::Mm));
    let filled = "Check the unit: mm was taken for these sizes and sketches";
    let nothing = "Guess: the unit is mm. Nothing on the drawing says it";
    let written = "Guess: the unit is mm, by the way its numbers are written";
    let likely = "Check the unit: the drawing does not name it. It was taken as mm";
    let other = "Check the unit: you chose mm, but the drawing says inches";
    let chosen = "Check the unit: you chose inches, and the drawing names none";
    for (name, unit, row, sure) in [
        ("mm-title-inch-tolerance", None, Some(filled), false),
        ("no-sign", None, Some(written), false),
        ("no-sign-at-all", None, Some(nothing), false),
        ("mm-by-lines", None, Some(likely), false),
        ("forms-fractions", mm, Some(other), false),
        ("no-sign", inch, Some(chosen), true),
        ("forms-fractions", None, None, true),
    ] {
        // SolidCraft makes another part than the sizes say, so there is none.
        let built = part(read_in("mm-by-title", None).unwrap_or_else(|w| panic!("{}", w.rule)));
        let solid = built.unwrap_or_else(|w| panic!("{}", w.rule)).solid;
        let mut host = StandIn::new(&solid);
        host.is_another();
        let opened = open(sheet(name), "x.pdf", Want { unit, ..MODEL }, &mut host).expect("opened");
        let design: Value = serde_json::from_str(&opened.design).expect("JSON");
        assert_eq!(only_views(&design), 2, "{name}");
        let features = design["features"].as_array().expect("features");
        let views = features.iter().filter_map(|f| f["name"].as_str());
        for view in views.filter(|n| n.ends_with("(no part)")) {
            assert_eq!(!view.starts_with("?? check this: "), sure, "{name}: {view}");
        }
        let items = opened.report["items"].as_array().expect("items");
        let rows = items.iter().filter(|i| i["code"] == "unit");
        let rows: Vec<&str> = rows.filter_map(|i| i["title"].as_str()).collect();
        assert_eq!(rows, row.into_iter().collect::<Vec<_>>(), "{name}");
        assert!(rows.iter().all(|r| r.chars().count() <= ROW));
        let scale = "Check the sketches: their scale is not sure";
        assert_eq!(items.iter().any(|i| i["title"] == scale), !sure, "{name}");
    }
}
