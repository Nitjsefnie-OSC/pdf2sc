//! What stands at a number: its tolerance, its limits, how often it is there, a thread, a depth, a word. Original code.

mod common;

use common::drawn::{leader, length, one, others_are_sure, read, sizes_of, two};
use common::{Sheet, text, with};
use pdf2sc_reader::sizes::{About, Doubt, Kind, Size, Sizes, Tolerance, Word};

/// A length of 40 with this text, on a sheet whose other sizes are sure.
fn forty(said: &str) -> Sizes {
    let all = read(&length(said, 60.0, 200.0, 80.0));
    others_are_sure(&all);
    all
}

fn is(size: &Size, upper: f64, lower: f64) -> bool {
    size.tolerance.is_some_and(|t: Tolerance| {
        (t.upper - upper).abs() < 1e-9 && (t.lower - lower).abs() < 1e-9
    })
}

#[test]
fn a_tolerance_behind_a_number_is_its_own() {
    for (said, upper, lower) in [
        ("40 \\2610.1", 0.1, -0.1),
        ("40 +0.2/-0.1", 0.2, -0.1),
        ("40 +0.2 0", 0.2, 0.0),
    ] {
        let all = forty(said);
        let size = one(&all, "40");
        assert!(is(size, upper, lower), "{said}: {size:?}");
        assert!(size.sure(), "{said}: {:?}", size.doubts);
    }
    // The other sizes have none, and nobody makes one up for them.
    assert!(one(&forty("40 \\2610.1"), "50").tolerance.is_none());
}

#[test]
fn a_tolerance_of_two_small_rows_is_read() {
    let small = |t: &str, x: f64, y: f64| format!("BT /F1 6 Tf 1 0 0 1 {x} {y} Tm ({t}) Tj ET\n");
    let more = length("40", 60.0, 200.0, 80.0)
        + &small("+0.2", 107.5, 208.0)
        + &small("-0.1", 107.5, 201.0);
    let all = read(&more);
    let size = one(&all, "40");
    assert!(is(size, 0.2, -0.1), "{size:?}");
}

#[test]
fn a_tolerance_that_is_not_understood_is_never_left_out_silently() {
    for said in [
        "40 \\2610,1,2",
        "40 +0.1 +",
        "40 H7",
        "40 \\2610.1 \\2610.2",
    ] {
        let all = forty(said);
        let mut found = all.sizes.iter().filter(|s| s.text.contains("40"));
        let size = found.next().unwrap_or_else(|| panic!("{said}: {all:#?}"));
        assert!(!size.sure() && !size.doubts.is_empty(), "{said}: {size:?}");
    }
}

#[test]
fn two_limits_are_one_size_that_asks() {
    let all = read(&(length("40.2", 60.0, 200.0, 80.0) + &text("39.9", 90.0, 190.0)));
    let size = one(&all, "40.2");
    assert!(!size.sure(), "{size:?}");
    let all = forty("40.2-39.9");
    assert!(
        !all.sizes
            .iter()
            .any(|s| s.text.starts_with("40") && s.sure())
    );
}

#[test]
fn a_count_is_read_and_never_a_part_of_the_size() {
    for said in ["2X 40", "2 X 40", "40 2X", "40 \\(2X\\)", "40 2 PLACES"] {
        let all = forty(said);
        let size = one(&all, "40");
        assert_eq!((size.value, size.count), (Some(40.0), 2), "{said}");
    }
    assert!(one(&forty("2X 40"), "40").sure());
    // Also once: then it is said, and else nobody has said it.
    for (said, counted) in [("1X 40", true), ("40", false)] {
        let all = forty(said);
        let size = one(&all, "40");
        assert_eq!((size.count, size.counted), (1, counted), "{said}");
    }
    // Ten times 40, or 10 by 40: a slot.
    let all = forty("10 x 40");
    assert!(!all.sizes.iter().any(|s| s.text == "40" && s.sure()));
}

#[test]
fn a_word_that_changes_a_size_asks() {
    for (said, word) in [
        ("40 TYP", Word::Typical),
        ("40 MAX", Word::AtMost),
        ("40 MIN", Word::AtLeast),
    ] {
        let all = forty(said);
        let size = one(&all, "40");
        assert!(size.doubts.contains(&Doubt::Word(word)), "{said}: {size:?}");
        assert!(!size.sure(), "{said}");
    }
    let all = forty("40 REF");
    assert!(one(&all, "40").reference && !one(&all, "40").sure());
}

#[test]
fn an_angle_is_in_degrees_and_no_length() {
    let all = read(&text("45\\260 \\2611\\260", 300.0, 200.0));
    let angle = one(&all, "45°");
    assert_eq!((angle.kind, angle.value), (Kind::Angle, Some(45.0)));
    assert!(is(angle, 1.0, -1.0), "{angle:?}");
    others_are_sure(&all);
}

#[test]
fn a_thread_and_a_depth_are_notes_with_their_whole_text() {
    let note = |said: &str, about: About, count: u32| {
        let all = read(&text(said, 300.0, 200.0));
        others_are_sure(&all);
        assert_eq!(all.sizes.len(), 2, "{said}: {all:#?}");
        let mut notes = all.notes.iter().filter(|n| n.about == about);
        let found = notes.next().unwrap_or_else(|| panic!("{said}: {all:#?}"));
        assert_eq!(found.count, count, "{said}");
        found.text.clone()
    };
    assert_eq!(note("M8x1.25", About::Thread, 1), "M8x1.25");
    assert_eq!(note("4X M6", About::Thread, 4), "4X M6");
    assert_eq!(note("1/4-20 UNC-2B", About::Thread, 1), "1/4-20 UNC-2B");
    assert!(note("12 DEEP", About::Depth, 1).contains("12"));
}

/// The hole is one size, how deep it goes is a note, and THRU is only a word of its name.
#[test]
fn a_hole_with_its_depth() {
    let all = read(&leader("\\33020 THRU", 300.0, 200.0, 20.0));
    let hole = one(&all, "Ø20");
    assert_eq!((hole.kind, hole.value), (Kind::Diameter, Some(20.0)));
    assert!(hole.sure(), "{:?}", hole.doubts);
    let all = read(&leader("\\33020 12 DEEP", 300.0, 200.0, 20.0));
    assert_eq!(one(&all, "Ø20").value, Some(20.0));
    let depth = |n: &&pdf2sc_reader::sizes::Note| n.about == About::Depth;
    assert!(all.notes.iter().any(|n| depth(&n)), "{all:#?}");
    // The same word twice: the second one can be meant for something else.
    let all = read(&leader("\\33020 THRU THRU", 300.0, 200.0, 20.0));
    assert!(!one(&all, "Ø20").sure(), "{:?}", one(&all, "Ø20"));
}

/// A comma behind a number can have a second number that was not read.
#[test]
fn a_comma_at_the_end_of_a_number_is_not_sure() {
    let all = forty("40,");
    assert!(!all.sizes.iter().any(|s| s.text.contains("40") && s.sure()));
}

/// 4 with a small 5 behind it can mean 4.5, and a small 2X behind 40 is a count.
#[test]
fn numbers_in_letters_of_two_sizes_are_never_one_sure_number() {
    let small = |a: &str, b: &str| {
        let row = format!("BT /F1 10 Tf 1 0 0 1 93 203 Tm ({a}) Tj /F1 6 Tf ({b}) Tj ET\n");
        let number = length("", 60.0, 200.0, 80.0);
        read(&(number[..number.find("BT").expect("a text")].to_string() + &row))
    };
    for (a, b) in [
        ("4", "0"),
        ("40", " \\2610.1"),
        ("40", "2X"),
        ("40 TH", "RU"),
    ] {
        let all = small(a, b);
        assert!(
            !all.sizes
                .iter()
                .any(|s| s.text != "100" && s.text != "50" && s.sure())
        );
    }
    assert_eq!(one(&small("40", "2X"), "40").count, 2);
}

#[test]
fn a_text_knows_its_parts_in_letters_of_one_size() {
    let row = "BT /F1 10 Tf 1 0 0 1 90 203 Tm (40) Tj /F1 8 Tf ( \\2610.1) Tj ET\n";
    let number = length("40", 60.0, 200.0, 80.0);
    let lines = &number[..number.find("BT").expect("a text")];
    let page = with(&(two() + lines + row)).read().expect("a drawing");
    let parts = &page.texts.last().expect("a text").parts;
    let said: Vec<&str> = parts.iter().map(|p| p.text.trim()).collect();
    assert_eq!(said, ["40", "±0.1"]);
    let all = page.sizes().expect("sizes");
    assert!(is(one(&all, "40"), 0.1, -0.1), "{all:#?}");
}

/// 1,575 is 1.575 or 1575: it is no limit then, as it is no size.
#[test]
fn a_limit_that_can_mean_two_things_is_not_taken() {
    let all = read(&length("40-1,575", 60.0, 200.0, 80.0));
    let size = one(&all, "40");
    assert_eq!(size.tolerance, None, "{size:?}");
    assert!(size.doubts.iter().any(|d| matches!(d, Doubt::Tolerance(_))));
}

fn commented(all: Vec<String>) -> Sizes {
    let refs: Vec<String> = (0..all.len()).map(|i| format!("{} 0 R", 8 + i)).collect();
    let mut sheet = Sheet {
        page: "/Annots 7 0 R",
        ..with(&two())
    };
    sheet.more.push(format!("[{}]", refs.join(" ")));
    sheet.more.extend(all);
    sizes_of(&sheet)
}

const AT: &str = "/Rect [140 335 180 355] /Contents (is 99 now)";

/// 2,000 links must not hide the comment behind them, and a comment that is not looked at is told at each size.
#[test]
fn no_comment_is_left_out_silently() {
    let link = "<< /Type /Annot /Subtype /Link /Rect [0 0 1 1] >>".to_string();
    let note = format!("<< /Type /Annot /Subtype /FreeText {AT} >>");
    let mut list = vec![link; 2000];
    list.push(note.clone());
    let all = commented(list);
    let told = Doubt::Comment("is 99 now".into());
    assert!(one(&all, "100").doubts.contains(&told));
    assert!(one(&all, "50").sure(), "{:?}", one(&all, "50"));

    let far = "<< /Type /Annot /Subtype /Text /Rect [0 0 1 1] >>".to_string();
    let mut list = vec![far; 2000];
    list.push(note);
    let long = format!("{}1", "9".repeat(60));
    let odd = format!("<< /Type /Annot /Subtype /Text /Rect [140 335 180 {long}] >>");
    for list in [list, vec![odd]] {
        let all = commented(list);
        for size in ["100", "50"] {
            let size = one(&all, size);
            assert!(size.doubts.contains(&Doubt::MoreComments), "{size:?}");
        }
    }
}
