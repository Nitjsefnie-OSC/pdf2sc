//! What kind of sheet it is (#301): in inch, in mm, with both, or mixed, and in which unit each size is then. Original code; all
//! sheets are made up. More of them are in tests/charts/units/kinds.

mod common;

use common::drawn::{length, one, sizes_of};
use common::{text, with};
use pdf2sc_reader::sizes::{Doubt, Proof, SheetKind, Sizes, Unit};

const MM: &str = "ALL DIMENSIONS IN MM";
const INCH: &str = "ALL DIMENSIONS IN INCHES";

/// Each number with its true length in mm. Two points are one mm.
fn sheet(sizes: &[(&str, f64)], words: &str) -> Sizes {
    let mut out = text(words, 60.0, 40.0);
    for (i, (number, mm)) in sizes.iter().enumerate() {
        let (x, y) = ([60.0, 330.0][i % 2], 350.0 - 60.0 * (i / 2) as f64);
        out += &length(number, x, y, 2.0 * mm);
    }
    sizes_of(&with(&out))
}

fn near(value: Option<f64>, to: f64) -> bool {
    value.is_some_and(|v| (v - to).abs() < 1e-9)
}

const PLAIN: [(&str, f64); 3] = [("100", 100.0), ("60", 60.0), ("40", 40.0)];

#[test]
fn a_size_with_its_own_sign_has_that_unit_and_no_mark() {
    for (text, own) in [
        ("1/2\"", "1/2\""),
        ("0.500 IN", "0.500 in"),
        (".500\"", ".500\""),
    ] {
        let all = sheet(&[PLAIN.as_slice(), &[(text, 12.7)]].concat(), MM);
        assert_eq!(all.kinds.kind, Some(SheetKind::Mixed), "{all:#?}");
        let size = one(&all, own);
        assert!(size.sure() && near(size.value, 12.7), "{size:?}");
        assert!(size.told.iter().any(|t| t.contains("12.7 mm")), "{size:?}");
        let [other] = all.kinds.others.as_slice() else {
            panic!("{:?}", all.kinds);
        };
        assert_eq!((other.unit, other.by), (Unit::Inch, Proof::OwnSign));
        assert!(all.sizes.iter().all(|s| s.sure()), "{all:#?}");
    }
}

/// The limits stand in inches too: .005 in is 0.127 mm.
#[test]
fn the_tolerance_goes_with_its_size() {
    let sizes = [PLAIN.as_slice(), &[("2.500\" \\261.005", 63.5)]].concat();
    let all = sheet(&sizes, MM);
    let limits = one(&all, "2.500\"").tolerance.expect("a tolerance");
    assert!((limits.upper - 0.127).abs() < 1e-9 && (limits.lower + 0.127).abs() < 1e-9);
}

/// No word says the unit of 100, 60 and 40. Their lines have the scale of the half inch only when they are mm.
#[test]
fn the_lines_say_the_unit_of_the_others() {
    let all = sheet(&[PLAIN.as_slice(), &[("1/2\"", 12.7)]].concat(), "PLATE");
    assert_eq!(
        (all.unit, all.kinds.kind),
        (Some(Unit::Mm), Some(SheetKind::Mixed))
    );
    let inch = [("4.000", 101.6), ("2.000", 50.8), ("22 mm", 22.0)];
    let all = sheet(&inch, "PLATE");
    assert_eq!(
        (all.unit, all.kinds.kind),
        (Some(Unit::Inch), Some(SheetKind::Mixed))
    );
    // A line that fits in neither unit: nobody can say it.
    let off = [("100", 100.0), ("60", 60.0), ("1/2\"", 40.0)];
    assert_eq!(sheet(&off, "PLATE").unit, None);
}

#[test]
fn a_size_without_a_sign_changes_its_unit_only_with_a_mark() {
    let all = sheet(&[PLAIN.as_slice(), &[(".500", 12.7)]].concat(), MM);
    let size = one(&all, ".500");
    assert!(near(size.value, 12.7), "{size:?}");
    assert_eq!(size.doubts, [Doubt::TakenIn(Unit::Inch)]);
    assert_eq!(all.kinds.others[0].by, Proof::Line);
    for (text, _) in PLAIN {
        assert!(one(&all, text).sure(), "{all:#?}");
    }
    let bearing = [
        ("4.000", 101.6),
        ("2.000", 50.8),
        ("1.500", 38.1),
        ("22", 22.0),
    ];
    let all = sheet(&bearing, INCH);
    let size = one(&all, "22");
    assert!(near(size.value, 22.0 / 25.4), "{size:?}");
    assert_eq!(size.doubts, [Doubt::TakenIn(Unit::Mm)]);
}

/// As many lines fit in mm as in inches: each number asks, and the kind is open.
#[test]
fn two_readings_that_fit_as_well_are_a_question() {
    let half = [
        ("100", 100.0),
        ("60", 60.0),
        ("2.000", 50.8),
        (".500", 12.7),
    ];
    for words in [MM, INCH] {
        let all = sheet(&half, words);
        assert!(all.kinds.is_open && all.kinds.kind.is_none(), "{all:#?}");
        let asks = |d: &Doubt| matches!(d, Doubt::WhichUnit | Doubt::DoesNotFit);
        for size in &all.sizes {
            assert!(size.doubts.iter().any(asks), "{size:?}");
        }
    }
}

/// What is bought says nothing about the unit of a sheet.
#[test]
fn a_thread_or_a_note_makes_no_mixed_sheet() {
    for (words, note, kind) in [
        (MM, "4X 1/4-20 UNC", SheetKind::Mm),
        (MM, "PLUG WITH 1/8 NPT", SheetKind::Mm),
        (MM, "MAKE FROM 1/2\" BAR STOCK", SheetKind::Mm),
        (MM, "USE A 1/4\" DRILL", SheetKind::Mm),
        (INCH, "4X M6", SheetKind::Inch),
        (INCH, "FITS 22 MM BEARING", SheetKind::Inch),
    ] {
        let sizes: Vec<(String, f64)> = match kind {
            SheetKind::Inch => vec![("4.000".into(), 101.6), ("2.000".into(), 50.8)],
            _ => vec![("100".into(), 100.0), ("60".into(), 60.0)],
        };
        let mut out = text(words, 60.0, 40.0) + &text(note, 330.0, 200.0);
        for (i, (number, mm)) in sizes.iter().enumerate() {
            out += &length(number, 60.0, 350.0 - 60.0 * i as f64, 2.0 * mm);
        }
        let all = sizes_of(&with(&out));
        assert_eq!(all.kinds.kind, Some(kind), "{note}: {all:#?}");
    }
}

/// A person who chose mm for a sheet that says inches has the last word: nothing is turned back.
#[test]
fn the_choice_against_the_sheet_is_kept() {
    let mut out = text(INCH, 60.0, 40.0);
    for (i, (number, mm)) in [("4.000", 101.6), ("2.000", 50.8)].iter().enumerate() {
        out += &length(number, 60.0, 350.0 - 60.0 * i as f64, 2.0 * mm);
    }
    let page = with(&out).read().unwrap();
    let all = page.sizes_in(Some(Unit::Mm)).unwrap();
    assert!(all.sizes.iter().all(|s| s.sure()), "{all:#?}");
    assert!(near(one(&all, "4.000").value, 4.0));
}
