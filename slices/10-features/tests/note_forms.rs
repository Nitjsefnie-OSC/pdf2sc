//! Forms of a note that were misread, or passed over, in silence (#317, the review of its pull request): each is read, or says that
//! it is not. Provenance: original code; the rules are those of docs/standards/RULES.md and docs/decisions/301-unit-kinds.md.

use pdf2sc_features::{Mouth, Row, rows};

fn one(text: &str) -> Row {
    let all = rows(text);
    assert_eq!(all.len(), 1, "{text}: {all:?}");
    all[0].clone()
}

#[test]
fn a_dash_between_a_whole_number_and_its_fraction_is_one_number() {
    for text in [
        "Ø.5 X 1-1/2 DEEP",
        "Ø.5 ↧1-1/2",
        "Ø.5 ↧1–1/2",
        "Ø.5 DEEP 1-1/2",
    ] {
        let row = one(text);
        assert_eq!((row.deep, row.unknown), (Some(1.5), false), "{text}");
        assert!(row.deep_fraction, "{text}");
    }
    assert_eq!(one("Ø1-1/4 THRU").diameter, Some(1.25));
    // With blanks it can be two numbers.
    let row = one("Ø.5 ↧1 - 1/2");
    assert_eq!((row.deep, row.unknown), (Some(1.5), true));
    // More than one is a fraction too, and one that is none is said.
    assert_eq!(one("Ø.5 X 13/8 DEEP").deep, Some(1.625));
    assert!(one("Ø.5 X 3/7 DEEP").unknown);
}

#[test]
fn a_mouth_with_a_stroke_or_a_dash_in_its_name() {
    for text in [
        "Ø.25 C/BORE Ø.5 X .2 DEEP",
        "Ø.25 C-BORE .5 X .2 DEEP",
        "Ø.25 C'BORE Ø.5 ↧.2",
    ] {
        let all = rows(text);
        assert_eq!(all.len(), 2, "{text}");
        assert_eq!((all[0].diameter, all[0].deep), (Some(0.25), None), "{text}");
        assert_eq!(all[1].mouth, Some(Mouth::Counterbore), "{text}");
        assert_eq!((all[1].diameter, all[1].deep), (Some(0.5), Some(0.2)));
        assert!(!all[0].unknown && !all[1].unknown, "{text}");
    }
    let sink = rows("Ø.25 C/SINK Ø.5 X 82°");
    assert_eq!(sink[1].mouth, Some(Mouth::Countersink));
}

#[test]
fn a_short_word_is_a_class_of_a_fit_or_it_is_not_known() {
    for text in [
        "Ø10 H7 THRU",
        "Ø10H7 ↧12",
        "Ø10 H7/g6",
        "Ø10 JS9",
        "M8 - 6H ↧12",
        "M8x1-4H5H",
        ".190-32 UNF-2B",
    ] {
        assert!(!one(text).unknown, "{text}");
    }
    for text in [
        "Ø.25 THRU CS .5 X 82°",
        "Ø.25 THRU CB .5",
        "Ø10 C2",
        "Ø10 W3 THRU",
        "Ø10 AB 7",
    ] {
        assert!(one(text).unknown, "{text}");
    }
}

#[test]
fn a_number_or_a_sign_that_nothing_takes_is_said() {
    for text in [
        "Ø6 X 12",
        "Ø6 THRU .5",
        "Ø6 THRU X 90°",
        "Ø6 ↧.25-.30",
        "Ø6 ↧2 ⌖",
        "Ø",
        "Ø5 Ø8 THRU",
        "M8 X 1.25 X 20",
        "M8 M10",
        "Ø9 ↧½",
    ] {
        assert!(one(text).unknown, "{text}");
    }
    for text in [
        "4X Ø6 THRU",
        "4 X Ø6",
        "2-Ø6 THRU",
        "4X .281 THRU",
        ".281 DRILL 4 HOLES",
        "Ø6 4 PLCS",
        "Ø.500 ±.005 THRU",
        "Ø10 +0.02/-0.01 ↧5",
        "Ø10 H7 (+0.018/0) THRU",
        "Ø.500 [12.7] THRU",
        "0'-4 1/2\" DIA.",
        "ALL HOLES THRU UNLESS OTHERWISE NOTED",
        "2. ALL HOLES TO BE DRILLED THRU",
    ] {
        assert!(!one(text).unknown, "{text}");
    }
    assert!(one("ALL HOLES THRU EXCEPT Ø8").unknown);
}

#[test]
fn an_inch_thread_keeps_its_outside_in_inches() {
    let outside = |text: &str| {
        let thread = one(text).thread.expect("a thread");
        (thread.nominal.expect("a size") * 1e6).round() / 1e6
    };
    assert_eq!(outside("10-32 UNF-2B THRU"), 0.19);
    assert_eq!(outside("4-40 UNC ↧.25"), 0.112);
    assert_eq!(outside("1-8 UNC"), 1.0);
    assert_eq!(outside("1-1/4-7 UNC-2B"), 1.25);
    assert_eq!(outside("1/4-20 UNC"), 0.25);
}

#[test]
fn a_number_that_stands_alone_before_a_mouth_is_a_row_of_its_own() {
    for text in [
        ".25 C/BORE .5 X .2 DEEP",
        ".25 DRILL C'BORE .5 X .2 DEEP",
        "DRILL .25, C'BORE .5 X .2 DEEP",
        ".25 DIA C'BORE .2 DEEP X .5",
        "4X .25 C/BORE .5 X .2 DEEP",
        ".25 4X C/BORE .5 X .2 DEEP",
        ".25 DRILL 4 HOLES C-BORE .5 X .2 DEEP",
        "4 HOLES .25 DRILL ⌴ .5 ↧.2",
        ".25 C'BORE .5 X .2 DEEP 4 PLCS",
    ] {
        let all = rows(text);
        assert_eq!(all.len(), 2, "{text}: {all:?}");
        assert!(all[0].bare && all[0].mouth.is_none(), "{text}");
        assert_eq!((all[0].diameter, all[0].deep), (None, None), "{text}");
        assert_eq!(all[1].mouth, Some(Mouth::Counterbore), "{text}");
        assert_eq!((all[1].diameter, all[1].deep), (Some(0.5), Some(0.2)));
        assert!(!all[0].unknown && !all[1].unknown, "{text}");
    }
    // A count alone is no hole.
    let all = rows("4X C/BORE .5 X .2 DEEP");
    assert_eq!((all.len(), all[0].mouth), (1, Some(Mouth::Counterbore)));
}

#[test]
fn a_note_says_the_same_without_the_sign_for_diameter_or_it_is_not_known() {
    for text in [
        "Ø.25 THRU C/BORE Ø.5 X .2 DEEP",
        "Ø.25 THRU C/BORE .2 DEEP X Ø.5",
        "C'BORE Ø.5 X .2 DEEP, Ø.25 DRILL THRU",
        "Ø.25 THRU Ø.5 C'BORE X .2 DEEP",
        "Ø.25 THRU Ø.5 X .2 DEEP C'BORE",
        "Ø.25 THRU CSK Ø.5 X 82°",
        "Ø.25 THRU CSK 82° X Ø.5",
        "Ø.25 THRU Ø.5 X 82° CSK",
        "Ø.25 THRU ⌴ Ø.5 ↧.5 ⌴ Ø.75 ↧.25",
        "Ø.25 THRU SF Ø.5",
        "Ø.5 ↧1-1/2",
        "Ø3/8 THRU",
        "ALL Ø.281 HOLES THRU",
    ] {
        for count in ["", "4X "] {
            let (with, without) = (
                rows(text),
                rows(&format!("{count}{}", text.replace('Ø', ""))),
            );
            if with.iter().chain(&without).any(|r| r.unknown) {
                assert!(without.iter().any(|r| r.unknown), "{count}{text}");
                continue;
            }
            assert_eq!(with.len(), without.len(), "{count}{text}");
            assert!(without[0].bare, "{count}{text}");
            assert_eq!(with[1..], without[1..], "{count}{text}");
            let same = |r: &Row| (r.deep, r.through, r.blind, r.angle);
            assert_eq!(same(&with[0]), same(&without[0]), "{count}{text}");
        }
    }
}

#[test]
fn a_dash_before_the_fraction_of_a_thread_can_be_a_count() {
    for text in ["2-1/4-20 UNC", "1-1/4-7 UNC-2B"] {
        assert!(one(text).unknown, "{text}");
    }
    for text in ["1/4-20 UNC", "1 1/4-7 UNC", "2X 1/4-20 UNC", "10-32 UNF"] {
        assert!(!one(text).unknown, "{text}");
    }
}
