//! The plain sizes of small sheets that the tests make: what is sure, and what has to ask. That the library finds what the page's
//! own reader finds is tested on all drawings by web/tests/sizes.mjs. Original code.

mod common;

use common::{Sheet, text, with};
use pdf2sc_reader::Refusal;
use pdf2sc_reader::sizes::{Doubt, Kind, Later, Size, Sizes, State, Unit};

fn head(x: f64, y: f64, way: f64) -> String {
    let back = x - 7.0 * way;
    format!("{x} {y} m {back} {} l {back} {} l f\n", y + 1.2, y - 1.2)
}

/// A dimension of `long` points from x on, with its number above the line, and what it measures at both ends.
fn length(number: &str, x: f64, y: f64, long: f64) -> String {
    let end = x + long;
    let mut out = format!("{x} {y} m {end} {y} l S\n");
    for at in [x, end] {
        out += &format!("{at} {} m {at} {} l S\n", y - 30.0, y + 4.0);
    }
    out += &(head(x, y, -1.0) + &head(end, y, 1.0));
    let half = 2.5 * number.chars().count() as f64;
    out + &text(number, x + long / 2.0 - half, y + 3.0)
}

fn round(x: f64, y: f64, r: f64) -> String {
    let k = 0.5523 * r;
    let (w, e, n, s) = (x - r, x + r, y + r, y - r);
    format!(
        "{e} {y} m {e} {} {} {n} {x} {n} c {} {n} {w} {} {w} {y} c {w} {} {} {s} {x} {s} c {} {s} {e} {} {e} {y} c S\n",
        y + k,
        x + k,
        x - k,
        y + k,
        y - k,
        x - k,
        x + k,
        y - k
    )
}

/// A leader from the right side of a round, along its middle line, with a text behind its end.
fn leader(said: &str, x: f64, y: f64, r: f64) -> String {
    let (tip, end) = (x + r, x + r + 40.0);
    round(x, y, r)
        + &format!("{tip} {y} m {end} {y} l S\n")
        + &head(tip, y, -1.0)
        + &text(said, end + 3.0, y - 3.5)
}

/// Two lengths that say a scale of 0.5 for each point, and the unit.
fn two() -> String {
    length("100", 60.0, 340.0, 200.0)
        + &length("50", 340.0, 340.0, 100.0)
        + &text("ALL DIMENSIONS IN MM", 60.0, 60.0)
}

fn sizes_of(sheet: &Sheet) -> Sizes {
    sheet.read().unwrap().sizes().unwrap()
}

fn read(more: &str) -> Sizes {
    sizes_of(&with(&(two() + more)))
}

fn one<'a>(all: &'a Sizes, text: &str) -> &'a Size {
    let mut found = all.sizes.iter().filter(|s| s.text == text);
    let size = found
        .next()
        .unwrap_or_else(|| panic!("no {text}: {all:#?}"));
    assert!(found.next().is_none(), "{text} is there twice");
    size
}

/// These sizes are as they are without what was added to the sheet.
fn others_are_sure(all: &Sizes) {
    for text in ["100", "50"] {
        assert!(one(all, text).sure(), "{text}: {:?}", one(all, text).doubts);
    }
}

#[test]
fn plain_lengths_are_sure_and_give_the_scale() {
    let all = read("");
    others_are_sure(&all);
    assert_eq!(all.sizes.len(), 2);
    assert_eq!(
        (all.unit, &all.units[..]),
        (Some(Unit::Mm), &[Unit::Mm][..])
    );
    assert_eq!(all.scale.state, State::Lines);
    assert!((all.scale.per_point.unwrap() - 0.5).abs() < 0.001);
    assert_eq!((all.scale.fit, all.scale.of), (2, 2));
    let long = one(&all, "100");
    assert_eq!((long.kind, long.value), (Kind::Length, Some(100.0)));
    // On the page as it is shown, y down.
    assert_eq!(long.points.len(), 2);
    for (point, x) in long.points.iter().zip([60.0, 260.0]) {
        assert!((point[0] - x).abs() < 0.1 && (point[1] - 60.0).abs() < 0.1);
    }
}

#[test]
fn a_diameter_and_a_radius_stand_at_their_round() {
    let all = read(&(leader("\\3303", 100.0, 200.0, 3.0) + &leader("R20", 300.0, 200.0, 40.0)));
    let radius = one(&all, "R20");
    assert_eq!((radius.kind, radius.value), (Kind::Radius, Some(20.0)));
    assert!(radius.sure(), "{:?}", radius.doubts);
    assert_eq!(radius.points.len(), 3);
    let hole = one(&all, "Ø3");
    assert_eq!((hole.kind, hole.fits), (Kind::Diameter, Some(true)));
    assert!(hole.sure(), "{:?}", hole.doubts);
}

#[test]
fn a_number_that_does_not_fit_its_line_asks() {
    let all = read(&length("70", 60.0, 200.0, 100.0));
    let wrong = one(&all, "70");
    assert_eq!(wrong.fits, Some(false));
    assert!(wrong.doubts.contains(&Doubt::DoesNotFit) && !wrong.sure());
    others_are_sure(&all);
}

#[test]
fn what_is_not_read_yet_is_said_and_never_sure() {
    let cases = [
        ("50 \\2610.1", "50", Later::Tolerance),
        ("2X 50", "50", Later::Count),
        ("50 TYP", "50", Later::Words),
        ("50 MAX", "50", Later::Words),
    ];
    for (said, text, later) in cases {
        let more = length(said, 60.0, 200.0, 100.0);
        let all = sizes_of(&with(
            &(length("100", 60.0, 340.0, 200.0) + &length("60", 340.0, 340.0, 120.0) + &more),
        ));
        let size = one(&all, text);
        assert!(
            size.doubts.contains(&Doubt::NotYet(later)),
            "{said}: {size:?}"
        );
        assert!(!size.sure(), "{said}");
    }
    let angle = read(&text("45\\260", 300.0, 200.0));
    assert!(angle.left.iter().any(|l| l.text == "45°"));
    assert_eq!(angle.sizes.len(), 2);
}

#[test]
fn a_size_in_brackets_is_only_for_reference() {
    let all = read(&length("\\(30\\)", 60.0, 200.0, 60.0));
    let size = one(&all, "30");
    assert!(size.reference && !size.sure());
}

#[test]
fn a_text_near_a_size_is_told() {
    let all = read(&(length("40", 60.0, 200.0, 80.0) + &text("SEE B", 108.0, 215.0)));
    let size = one(&all, "40");
    let near = |d: &Doubt| matches!(d, Doubt::Near(text) if text.contains("SEE"));
    assert!(size.doubts.iter().any(near), "{:?}", size.doubts);
    others_are_sure(&all);
}

#[test]
fn a_comment_of_the_file_at_a_size_is_told() {
    let mut sheet = with(&two());
    sheet.page = "/Annots [7 0 R]";
    let at = "/Rect [140 335 180 355]";
    sheet.more.push(format!(
        "<< /Type /Annot /Subtype /FreeText {at} /Contents (is 99 now) >>"
    ));
    let all = sizes_of(&sheet);
    let told = Doubt::Comment("is 99 now".into());
    assert!(one(&all, "100").doubts.contains(&told), "{all:#?}");
    assert!(one(&all, "50").sure());
}

/// A soft mask can hide each line that is drawn under it.
#[test]
fn a_size_at_lines_that_may_be_hidden_is_never_sure() {
    let mut sheet = with(&two());
    sheet.content = format!("/Mask gs\n{}", sheet.content);
    sheet.resources = "/Properties << /On 5 0 R /Off 6 0 R >> /ExtGState << /Mask << /SMask << /S /Alpha /G 7 0 R >> >> >>";
    let form = "/Type /XObject /Subtype /Form /BBox [0 0 600 400] /Group << /S /Transparency >>";
    sheet.more.push(common::stream(form, "0 0 600 400 re f"));
    assert!(sheet.read().unwrap().unsure > 0);
    let all = sizes_of(&sheet);
    assert_eq!(all.sizes.len(), 2);
    for size in &all.sizes {
        assert!(size.doubts.contains(&Doubt::UnsureLines) && !size.sure());
    }
}

/// The clip cuts the last digit away: 40 can be a part of 405.
#[test]
fn a_text_that_is_seen_in_part_is_never_sure() {
    let number = length("40", 60.0, 200.0, 80.0);
    assert!(one(&read(&number), "40").sure());
    let (lines, letters) = number.split_at(number.find("BT").unwrap());
    let all = read(&format!("{lines}q 0 0 101 400 re W n {letters}Q\n"));
    assert!(!all.sizes.iter().any(|s| s.text == "40" && s.sure()));
}

#[test]
fn two_units_are_a_question() {
    let all = read(&text("DIMENSIONS IN INCHES", 300.0, 60.0));
    assert_eq!((all.unit, all.units.len()), (None, 2));
}

/// The lengths and the words agree only in mm: that is a proposal, and the sheet still names no unit.
#[test]
fn a_unit_that_only_the_scale_says_is_a_proposal() {
    // 1:1, and 1 mm is 72 / 25.4 points.
    let point = 72.0 / 25.4;
    let content = length("60", 60.0, 340.0, 60.0 * point)
        + &length("40", 340.0, 340.0, 40.0 * point)
        + &text("SCALE 1:1", 60.0, 60.0);
    let all = sizes_of(&with(&content));
    assert_eq!(all.scale.state, State::Unit, "{all:#?}");
    assert_eq!((all.unit, all.scale.unit), (None, Some(Unit::Mm)));
}

/// A crowd of small strokes on one place, each of which lies near thousands of others.
#[test]
fn a_page_that_takes_too_long_is_refused() {
    let lines: String = (0..18_000)
        .map(|i| {
            let x = 200.0 + f64::from(i * 7919 % 10_007) / 100.0;
            let y = 100.0 + f64::from(i * 104_729 % 10_009) / 100.0;
            format!("{x} {y} m {} {} l S\n", x + 4.0, y + 5.0)
        })
        .collect();
    let page = with(&(two() + &lines)).read().unwrap();
    assert_eq!(page.sizes().unwrap_err(), Refusal::Crowded);
}
