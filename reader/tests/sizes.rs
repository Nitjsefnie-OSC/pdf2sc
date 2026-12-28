//! The plain sizes of small sheets that the tests make: what is sure, and what has to ask. That the library finds what the page's
//! own reader finds is tested on all drawings by web/tests/sizes.mjs. Original code.

mod common;

use common::drawn::{leader, length, one, others_are_sure, read, sizes_of, two};
use common::{text, with};
use pdf2sc_reader::Refusal;
use pdf2sc_reader::sizes::{Doubt, Kind, State, Unit};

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

/// The sign and its number are two texts with a letter height between them (#126).
#[test]
fn a_sign_a_little_away_belongs_to_its_number() {
    let sign = leader("\\330", 100.0, 200.0, 3.0);
    let all = read(&(sign.clone() + &text("3", 164.0, 196.5)));
    let hole = one(&all, "Ø3");
    assert_eq!((hole.kind, hole.fits), (Kind::Diameter, Some(true)));
    assert!(hole.sure(), "{:?}", hole.doubts);
    // Three letter heights away it is no sign of this number.
    let all = read(&(sign + &text("3", 184.0, 196.5)));
    assert!(!all.sizes.iter().any(|s| s.kind == Kind::Diameter));
}

#[test]
fn the_letter_n_is_a_sign_only_where_a_circle_shows_it() {
    let all = read(&(leader("n3", 100.0, 200.0, 3.0) + &text("n7", 300.0, 200.0)));
    let hole = one(&all, "Ø3");
    assert_eq!((hole.kind, hole.fits), (Kind::Diameter, Some(true)));
    assert!(hole.sure() && hole.told.len() == 1, "{hole:?}");
    let alone = one(&all, "Ø7");
    assert_eq!(alone.kind, Kind::Diameter);
    assert!(alone.doubts.contains(&Doubt::LetterN) && !alone.sure());
    others_are_sure(&all);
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
