//! The sheets of tests/unit all the way to the part (#187): which unit is taken, and that no part is 25.4 times too large or too
//! small. The volumes are those of tests/unit/make.py, by school arithmetic. Original code.

use crate::edges::Skin;
use crate::part::{Why, part};
use crate::sizes::{Read, Source, read};
use crate::tests::StandIn;
use crate::unit::{Choice, WRONG};
use crate::{Then, Want, open};
use pdf2sc_reader::Drawing;
use pdf2sc_reader::sizes::Unit;
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn sheet(name: &str) -> Vec<u8> {
    let path = format!("{}/../../tests/unit/{name}.pdf", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(path).expect("the drawing")
}

fn truth() -> BTreeMap<String, Value> {
    serde_json::from_str(include_str!("../../../tests/unit/truth.json")).expect("JSON")
}

fn read_in(name: &str, chosen: Option<Unit>) -> Result<Read, Why> {
    let drawing = Drawing::open(sheet(name)).expect("a PDF");
    let page = drawing.read(0).expect("a page");
    let sizes = page.sizes_in(chosen).map_err(|e| e.to_string());
    let source = Source {
        name: "x.pdf",
        sha256: &"a".repeat(64),
        pages: 1,
    };
    let choice = chosen.map(|unit| Choice::new(&page, unit).expect("its sizes"));
    read(&page, &sizes.expect("its sizes"), &source, choice.as_ref())
}

/// The volume and the box in mm, the box from the smallest side on.
fn made(name: &str, chosen: Option<Unit>) -> Result<(f64, [f64; 3]), String> {
    let built = part(read_in(name, chosen).map_err(|w| w.line)?).map_err(|w| w.line)?;
    let ends = Skin::new(&built.solid).ends().expect("a box");
    let mut sides = [0, 1, 2].map(|k| ends[1][k] - ends[0][k]);
    sides.sort_by(f64::total_cmp);
    Ok((built.solid.volume(), sides))
}

fn is(name: &str, got: &(f64, [f64; 3]), right: &Value, times: f64) {
    let number = |v: &Value| v.as_f64().expect("a number");
    let volume = number(&right["volume_mm3"]) * times.powi(3);
    assert!((got.0 / volume - 1.0).abs() < 1e-3, "{name}: {got:?}");
    let mut sides: Vec<f64> = right["box_mm"]
        .as_array()
        .expect("a box")
        .iter()
        .map(|v| number(v) * times)
        .collect();
    sides.sort_by(f64::total_cmp);
    for (a, b) in got.1.iter().zip(sides) {
        assert!((a - b).abs() < 1e-6 * b, "{name}: {got:?}");
    }
}

#[test]
fn each_sheet_gives_its_part_or_none() {
    let mut wrong = Vec::new();
    for (name, right) in truth() {
        match (made(&name, None), right.is_null()) {
            (Ok(got), false) => is(&name, &got, &right, 1.0),
            (Err(_), true) => {}
            (got, _) => wrong.push(format!("{name}: {got:?}")),
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The unit is not named: each number of the part says why it was taken. Named: none of them does.
#[test]
fn a_likely_unit_is_to_be_checked_at_each_size() {
    for (name, right) in truth() {
        if right.is_null() {
            continue;
        }
        let read = read_in(&name, None).unwrap_or_else(|w| panic!("{name}: {}", w.line));
        let said = |n: usize| {
            let all = read.doubts.get(&n).into_iter().flatten();
            all.into_iter()
                .any(|d| d.contains("does not name its unit"))
        };
        let sizes = read.file.dimensions.iter().enumerate();
        let sizes = sizes.filter(|(_, d)| d.value.is_some());
        let sizes: Vec<bool> = sizes.map(|(n, _)| said(n)).collect();
        assert!(sizes.len() > 6, "{name}");
        let likely = !name.starts_with("forms-");
        assert!(sizes.iter().all(|s| *s == likely), "{name}: {sizes:?}");
    }
}

/// The person's word goes, also where the drawing says nothing or too much. The same numbers in the other unit are another part.
#[test]
fn the_person_can_choose_the_unit() {
    let all = truth();
    let (metric, thin) = (&all["mm-by-title"], &all["inch-by-fractions"]);
    for name in ["one-sign", "both-named", "mm-numbers-inch-thread"] {
        let got = made(name, Some(Unit::Mm)).expect(name);
        is(name, &got, metric, 1.0);
        let got = made(name, Some(Unit::Inch)).expect(name);
        is(name, &got, metric, 25.4);
    }
    let got = made("inch-numbers-mm-lines", Some(Unit::Inch)).expect("a part");
    is("inch-numbers-mm-lines", &got, thin, 1.0);
    // Its thickness of 0.375 is written as 0.38.
    let got = made("no-sign", Some(Unit::Inch)).expect("a part");
    assert!((got.1[0] - 0.38 * 25.4).abs() < 1e-9, "{got:?}");
    // No choice makes a part of what is not read.
    for name in ["scan", "letters-as-lines", "sizes-by-letters"] {
        assert!(made(name, Some(Unit::Mm)).is_err(), "{name}");
    }
}

/// The first line, for a part and for a review. SolidCraft opens nothing when it has more than 240 letters.
fn summary(name: &str, unit: Unit) -> String {
    let built = part(read_in(name, Some(unit)).unwrap_or_else(|w| panic!("{}", w.line)));
    let mut host = StandIn::new(&built.unwrap_or_else(|w| panic!("{}", w.line)).solid);
    let [line, review] = [Then::Model, Then::Review].map(|then| {
        let unit = Some(unit);
        let opened = open(sheet(name), "x.pdf", Want { then, unit }, &mut host).expect("opened");
        let line = opened.report["summary"].as_str().expect("a line");
        assert!(line.len() < 240 && !line.ends_with("..."), "{line}");
        line.to_string()
    });
    assert_eq!(
        line.contains("You chose "),
        review.contains("You chose mm, ") || review.contains("You chose inches, ")
    );
    line
}

/// SolidCraft remembers the choice, so it can be left over from the drawing before.
#[test]
fn a_choice_against_the_drawing_stands_in_the_first_line() {
    let line = summary("forms-fractions", Unit::Mm);
    let said = "You chose mm, but the drawing says inches.";
    assert!(line.contains(said), "{line}");
    let line = summary("mm-by-lines", Unit::Inch);
    assert!(
        line.contains("You chose inches, but the sheet speaks for mm. "),
        "{line}"
    );
    let line = summary("both-named", Unit::Inch);
    assert!(line.contains("but the drawing names mm too."), "{line}");
    // Nothing on the sheet is against it, and still it is only a choice.
    for (name, is_told) in [("no-sign", true), ("forms-fractions", false)] {
        let read = read_in(name, Some(Unit::Inch)).unwrap_or_else(|w| panic!("{}", w.line));
        let told = read
            .about
            .iter()
            .any(|(_, t)| t.contains("You chose inches."));
        assert_eq!(told, is_told, "{name}: {:?}", read.about);
    }
    for (name, unit) in [("forms-fractions", Unit::Inch), ("mm-by-lines", Unit::Mm)] {
        let line = summary(name, unit);
        assert!(
            line.starts_with("The part is built") && !line.contains("You chose"),
            "{line}"
        );
    }
}

/// The scale of the title block fits the lines in the other unit only. In the chosen one it fits nothing, and that is no fault of
/// the title block.
#[test]
fn a_choice_against_the_title_block_alone_is_told_at_each_size() {
    let all = truth();
    for (name, wrong, times, said) in [
        (
            "mm-by-title-alone",
            Unit::Inch,
            25.4,
            "You chose inches, but the sheet speaks for mm",
        ),
        (
            "inch-by-title-alone",
            Unit::Mm,
            1.0 / 25.4,
            "You chose mm, but the sheet speaks for inches",
        ),
    ] {
        is(
            name,
            &made(name, Some(wrong)).expect(name),
            &all[name],
            times,
        );
        let line = summary(name, wrong);
        assert!(
            line.contains(&format!("{said}. Check each size.")),
            "{line}"
        );
        let read = read_in(name, Some(wrong)).unwrap_or_else(|w| panic!("{}", w.line));
        let sizes = read.file.dimensions.iter().enumerate();
        for (n, _) in sizes.filter(|(_, d)| d.value.is_some()) {
            let told = read.doubts.get(&n).into_iter().flatten();
            assert!(told.into_iter().any(|d| d.starts_with(said)), "{name}: {n}");
        }
        let about: Vec<&str> = read.about.iter().map(|a| a.0).collect();
        assert_eq!(about, [WRONG], "{name}");
    }
}

/// In a wrong unit a good sheet can give no part. The reason alone would send the person to the wrong place.
#[test]
fn a_choice_against_the_drawing_is_told_without_a_part_too() {
    for (name, wrong, said) in [
        (
            "../drawings/15-shop-sheet",
            Unit::Mm,
            "You chose mm, but the drawing says inches.",
        ),
        (
            "inch-one-size-in-mm",
            Unit::Inch,
            "You chose inches, but the sheet speaks for mm.",
        ),
    ] {
        for then in [Then::Model, Then::Review] {
            let built = part(read_in("mm-by-lines", None).unwrap_or_else(|w| panic!("{}", w.line)));
            let mut host = StandIn::new(&built.unwrap_or_else(|w| panic!("{}", w.line)).solid);
            let unit = Some(wrong);
            let opened = open(sheet(name), "x.pdf", Want { then, unit }, &mut host);
            let report = opened.expect("opened").report;
            let line = report["summary"].as_str().expect("a line");
            assert!(line.contains(said), "{name}: {line}");
            let items = report["items"].as_array().expect("items");
            let told = items.iter().filter(|i| i["title"] == WRONG).count();
            assert_eq!(told, 1, "{name}: {items:#?}");
            if then == Then::Model {
                let start = format!("The drawing is open. {said} No part is built: ");
                assert!(line.starts_with(&start), "{line}");
            }
        }
    }
}

#[test]
fn the_units_are_those_of_the_manifest() {
    let manifest: Value = serde_json::from_str(include_str!("../plugin.json")).expect("JSON");
    let unit = &manifest["runtime"]["entries"][0]["input_schema"]["properties"]["unit"];
    let read = |v: &Value| Want::new(&json!({"unit": v}).to_string()).unit;
    assert_eq!(read(&unit["default"]), None);
    let all: Vec<_> = unit["enum"]
        .as_array()
        .expect("choices")
        .iter()
        .map(read)
        .collect();
    assert_eq!(all, [None, Some(Unit::Inch), Some(Unit::Mm)]);
}
