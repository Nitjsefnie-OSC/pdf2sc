//! Notes with each size in two units, as texts alone (#418). Original code; all texts are made up.

use super::settle;
use crate::sizes::Unit;
use crate::sizes::doubt::Doubt;
use crate::sizes::reading::Reading;
use crate::sizes::run::Run;
use crate::sizes::words::read_run;

fn read(text: &str, unit: Unit) -> Vec<Reading> {
    read_run(&Run::plain(text), Some(unit))
}

/// The number of the sheet's unit stays, in both orders and in both kinds of brackets.
#[test]
fn one_number_stays_of_each_two() {
    for (text, mm, inch) in [
        ("Ø.35[9] ↧.47[12]", "Ø9 ↧12", "Ø.35 ↧.47"),
        (
            "4X Ø9 [.354] X 12 [.472] DEEP",
            "4X Ø9 X 12 DEEP",
            "4X Ø.354 X .472 DEEP",
        ),
        ("⌴Ø14.0 (.551) ↧6.0 (.236)", "⌴Ø14.0 ↧6.0", "⌴Ø.551 ↧.236"),
        ("CSK Ø.71[18] X 90°", "CSK Ø18 X 90°", "CSK Ø.71 X 90°"),
        (
            "C'BORE Ø.55[14]X.24[6]DEEP",
            "C'BORE Ø14 X6 DEEP",
            "C'BORE Ø.55 X.24 DEEP",
        ),
        (
            "1/4-20 UNC ↧.5 [12.7]",
            "1/4-20 UNC ↧12.7",
            "1/4-20 UNC ↧.5",
        ),
        (".06 [1.5] X 45°", "1.5 X 45°", ".06 X 45°"),
        ("Ø5/8 [15.9] ↧3/8 [9.5]", "Ø15.9 ↧9.5", "Ø5/8 ↧3/8"),
        // Rounded, and cut off: .283 is 7.188.
        ("Ø.283 [7.18] ↧.25 [6]", "Ø7.18 ↧6", "Ø.283 ↧.25"),
        (
            "Ø.35[9] THRU (4 PLCS)",
            "Ø9 THRU (4 PLCS)",
            "Ø.35 THRU (4 PLCS)",
        ),
    ] {
        for (unit, want) in [(Unit::Mm, mm), (Unit::Inch, inch)] {
            let got = settle(text, Some(unit)).map(|s| s.text);
            assert_eq!(got.as_deref(), Some(want), "{text} in {unit}");
        }
    }
}

#[test]
fn what_is_no_such_note_stays_as_it_was() {
    for text in [
        // One size alone: twice.rs and dual.rs.
        "Ø.55[14] THRU",
        "1.000 [25.40]",
        "Ø9 ↧12",
        "4X Ø9 ↧12 (2 PLCS)",
        // Round brackets with another number in them.
        "Ø9 (4) ↧12",
        "Ø9 (.6) ↧12",
        // Three numbers.
        "Ø9 [.354] [.36] ↧12 [.472]",
        // In which unit are these limits?
        "⌴Ø.551 [14] ±.005",
    ] {
        assert!(settle(text, Some(Unit::Mm)).is_none(), "{text}");
    }
}

#[test]
fn each_size_of_the_note_has_its_own_second_number() {
    let reads = read("⌴Ø.55[14] ↧.24[6]", Unit::Mm);
    let [bore, deep] = &reads[..] else {
        panic!("{reads:?}");
    };
    assert_eq!((bore.value, bore.text.as_str()), (Some(14.0), "Ø14"));
    assert!(bore.told.iter().any(|t| t.contains(": .55.")), "{bore:?}");
    assert_eq!(deep.text, "↧6");
    assert!(deep.told.iter().any(|t| t.contains(": .24.")), "{deep:?}");
    assert!(reads.iter().all(|r| r.doubts.is_empty()), "{reads:?}");
}

/// The doubt stands at the size that has it, and only there.
#[test]
fn two_numbers_that_do_not_agree_ask() {
    let is = |r: &Reading| {
        r.doubts
            .iter()
            .any(|d| matches!(d, Doubt::NotTheSame { .. }))
    };
    for unit in [Unit::Mm, Unit::Inch] {
        for (text, wrong) in [
            ("⌴Ø.55[16] ↧.24[6]", [true, false]),
            ("⌴Ø.55[14] ↧.24[8]", [false, true]),
            ("Ø14 [.63] ↧6 [.236]", [true, false]),
            // 6.9 mm is no 6, and .3 is no 6 mm.
            ("⌴Ø14 [.551] ↧6 [.272]", [false, true]),
            ("⌴Ø.55 [14] ↧.3 [6]", [false, true]),
        ] {
            let got: Vec<bool> = read(text, unit).iter().map(is).collect();
            assert_eq!(got, wrong, "{text} in {unit}");
        }
        assert!(read("CSK Ø.55[16] X 90°", unit).iter().any(is));
    }
}

/// The hole is taken in the unit of its brackets. The depth has only one number, and that can be in the other unit.
#[test]
fn a_depth_with_one_number_asks_when_the_hole_was_turned() {
    let deep = |text: &str, unit| {
        let reads = read(text, unit);
        reads.last().map(|r| r.doubts.clone()).unwrap_or_default()
    };
    assert_eq!(deep("⌴Ø.55[14] ↧.24", Unit::Mm), [Doubt::DepthUnit]);
    assert_eq!(deep("⌴Ø.55[14] X .24 DEEP", Unit::Mm), [Doubt::DepthUnit]);
    assert_eq!(deep("⌴Ø.55[14] ↧.24", Unit::Inch), []);
}

/// A number without a second one asks when it is written like those of the other unit, and else not.
#[test]
fn a_number_alone_that_looks_like_the_other_unit_asks() {
    let asks = |text: &str, unit| {
        let reads = read(text, unit);
        reads.iter().any(|r| r.doubts.contains(&Doubt::DepthUnit))
    };
    for (text, unit, want) in [
        ("⌴Ø14 ↧.24 [6]", Unit::Inch, true),
        ("⌴Ø14 ↧.240 [6.1]", Unit::Inch, true),
        ("⌴Ø14 [.55] ↧.24", Unit::Mm, true),
        ("⌴Ø.55 [14] ↧6", Unit::Inch, true),
        ("Ø9 [.354] ↧12", Unit::Mm, false),
        ("Ø9.5 ↧12 [.472]", Unit::Mm, false),
        ("Ø.35 [9] ↧.5", Unit::Inch, false),
        ("Ø1 [25.4] ↧.5", Unit::Inch, false),
        // The 1 is the pitch.
        ("M6X1 ↧12 [.472]", Unit::Inch, false),
    ] {
        assert_eq!(asks(text, unit), want, "{text} in {unit}");
    }
}

/// Then all sizes of the note are in the unit of its first number, also when the order changes in it.
#[test]
fn a_sheet_without_a_unit_never_mixes_them() {
    for (text, want) in [
        ("⌴Ø.55[14] ↧6[.24]", "⌴Ø.55 ↧.24"),
        ("⌴Ø14[.55] ↧.24[6]", "⌴Ø14 ↧6"),
        ("Ø.71[18] CSK 82°", "Ø.71 CSK 82°"),
    ] {
        let got = settle(text, None).map(|s| s.text);
        assert_eq!(got.as_deref(), Some(want), "{text}");
    }
    let unit = |text: &str| read_run(&Run::plain(text), None)[0].unit;
    assert_eq!(unit("⌴Ø14[.55] ↧6[.24]"), Some(Unit::Mm));
    // Two numbers that do not agree say none.
    assert_eq!(unit("⌴Ø14[.63] ↧6[.24]"), None);
}

/// 14 mm can also be fourteen of them.
#[test]
fn a_whole_number_in_round_brackets_asks() {
    let reads = read("⌴Ø.55 (14) ↧.24 (6.1)", Unit::Inch);
    assert_eq!(reads[0].doubts, [Doubt::MaybeCount("(14)".into())]);
    assert!(reads[1].doubts.is_empty(), "{reads:?}");
}

#[test]
fn limits_are_those_of_the_number_that_stays() {
    let limits = |r: &Reading| r.tolerance.map(|t| [t.upper, t.lower]);
    let reads = read("Ø.354 ±.005 [9 ±0.13] ↧.5 [12.7]", Unit::Mm);
    assert_eq!(limits(&reads[0]), Some([0.13, -0.13]), "{reads:?}");
    assert!(reads[0].doubts.is_empty(), "{reads:?}");
    for text in [
        "Ø.354 ±.005 [9 ±0.5] ↧.5 [12.7]",
        "Ø.354 ±.005 [9] ↧.5 [12.7]",
    ] {
        let reads = read(text, Unit::Mm);
        let says = |d: &Doubt| matches!(d, Doubt::OtherSays(_));
        assert!(reads[0].doubts.iter().any(says), "{text}: {reads:?}");
    }
}
