//! A number with THRU and without a sign: a hole, or the width of a slot, by the line that it stands at (#310). Original code.

mod common;

use common::drawn::{leader, length, one, others_are_sure, read, round};
use common::text;
use pdf2sc_reader::sizes::{Doubt, Kind, Odd};

#[test]
fn at_a_line_and_no_circle_the_length_stays() {
    let all = read(&length("30 THRU", 60.0, 200.0, 60.0));
    let slot = one(&all, "30");
    assert_eq!((slot.kind, slot.value), (Kind::Length, Some(30.0)));
    assert_eq!((slot.fits, slot.points.len()), (Some(true), 2));
    // It can be a hole that is seen from its side.
    assert_eq!(slot.others, ["Ø30"]);
    assert!(slot.doubts.contains(&Doubt::Odd(Odd::SlotOrHole)) && !slot.sure());
    others_are_sure(&all);
}

#[test]
fn at_a_circle_it_is_a_hole_by_its_word() {
    let across = length("30 THRU", 60.0, 200.0, 60.0) + &round(90.0, 200.0, 30.0);
    for drawn in [leader("30 THRU", 100.0, 200.0, 30.0), across] {
        let all = read(&drawn);
        let hole = one(&all, "Ø30");
        assert_eq!((hole.kind, hole.fits), (Kind::Diameter, Some(true)));
        let by_word = Doubt::ByWord("THRU".into());
        assert!(hole.doubts.contains(&by_word) && !hole.sure());
        others_are_sure(&all);
    }
}

#[test]
fn a_sign_stays_at_a_line() {
    let all = read(&length("\\33030 THRU", 60.0, 200.0, 60.0));
    let hole = one(&all, "Ø30");
    assert_eq!((hole.kind, hole.value), (Kind::Diameter, Some(30.0)));
    assert!(hole.sure(), "{:?}", hole.doubts);
}

/// 4 THRU HOLES is how many, and never Ø4.
#[test]
fn so_many_holes_that_go_through_are_a_count() {
    let below = text("4 THRU HOLES", 167.0, 184.5);
    let all = read(&(leader("\\33024", 100.0, 200.0, 24.0) + &below));
    let hole = one(&all, "Ø24");
    assert_eq!((hole.count, hole.counted), (4, true));
    assert!(hole.words.iter().any(|w| w == "THRU"), "{hole:?}");
    assert!(!hole.sure());
    assert!(!all.sizes.iter().any(|s| s.value == Some(4.0)));
    others_are_sure(&all);
}
