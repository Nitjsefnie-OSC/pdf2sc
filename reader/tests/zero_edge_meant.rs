//! Which zero is meant (#370), when what speaks against the one that fits stands in another row, or is a zero whose line was not found.
//! zero_edge_two.rs has the cases inside one row with both zeros. Original code.

mod common;

use common::drawn::one;
use common::zero::{LEFT, LOW, above, at, plate, read_in, right, row, side};
use pdf2sc_reader::sizes::{Doubt, Sizes, Unit};

/// Where the second view begins, from the first one.
const NEXT: f64 = 230.0;

/// Numbers below the views, at the ends of lines that run down.
fn low(numbers: &[(&str, f64)]) -> String {
    let one = |(said, x): &(&str, f64)| above(said, &[[*x, -104.0], [*x, -134.0]]);
    numbers.iter().map(one).collect()
}

/// Numbers in a row of their own above the one next to the views.
fn high(numbers: &[(&str, f64)]) -> String {
    let one = |(said, x): &(&str, f64)| above(said, &[[*x, 54.0], [*x, 84.0]]);
    numbers.iter().map(one).collect()
}

fn asks(all: &Sizes, text: &str, doubt: Doubt) {
    let size = one(all, text);
    assert!(size.doubts.contains(&doubt), "{size:?}");
}

fn are_sure(all: &Sizes, texts: &[&str]) {
    for text in texts {
        assert!(one(all, text).sure(), "{:?}", one(all, text));
    }
}

/// Two views of 80 and 50 mm side by side, each with a zero at its left end above it.
fn two_views(below: &[(&str, f64)]) -> Sizes {
    let numbers = [("0", 0.0), ("80", 160.0), ("0", NEXT), ("15", NEXT + 30.0)];
    let views = plate(LEFT, LOW, 160.0, 100.0) + &plate(LEFT + NEXT, LOW, 100.0, 100.0);
    read_in(Unit::Mm, &(views + &row(&numbers) + &low(below)))
}

#[test]
fn a_number_below_that_leads_over_a_zero_of_the_row_above_asks() {
    let all = two_views(&[("140", NEXT + 50.0)]);
    asks(&all, "140", Doubt::OtherZero);
    are_sure(&all, &["80", "15"]);
}

#[test]
fn a_number_below_that_is_nearest_to_its_zero_is_sure() {
    let all = two_views(&[("40", NEXT + 80.0)]);
    are_sure(&all, &["80", "15", "40"]);
    at(&all, "40", 0, [LEFT + NEXT, LEFT + NEXT + 80.0]);
}

#[test]
fn a_zero_of_another_row_that_fits_as_well_makes_a_number_ask() {
    // The 50 is midway between the zero of its row and that of the row below, which is measured from the right end.
    let rows = row(&[("0", 0.0), ("20", 40.0), ("50", 100.0)]);
    let rows = rows + &low(&[("0", 200.0), ("35", 130.0)]);
    let all = read_in(Unit::Mm, &(plate(LEFT, LOW, 200.0, 100.0) + &rows));
    asks(&all, "50", Doubt::TwoZeros);
    are_sure(&all, &["20", "35"]);
}

#[test]
fn a_zero_of_another_view_on_the_way_to_the_own_zero_is_no_doubt() {
    // The row below is measured from the middle, and nothing of the row above fits there.
    let rows = row(&[("0", 0.0), ("30", 60.0), ("90", 180.0)]);
    let rows = rows + &low(&[("0", 100.0), ("35", 170.0)]);
    let all = read_in(Unit::Mm, &(plate(LEFT, LOW, 200.0, 100.0) + &rows));
    are_sure(&all, &["30", "90", "35"]);
    at(&all, "90", 0, [LEFT, LEFT + 180.0]);
}

#[test]
fn a_number_without_a_zero_in_its_row_asks_when_a_zero_of_any_row_stands_between() {
    // Two rows with a zero, one above the other, and the 90 in a third one: it fits the first zero and leads over the second one.
    let rows = row(&[("0", 100.0), ("35", 170.0)]) + &high(&[("0", 0.0), ("30", 60.0)]);
    let views = plate(LEFT, LOW, 200.0, 100.0);
    let all = read_in(Unit::Mm, &(views + &rows + &low(&[("90", 180.0)])));
    asks(&all, "90", Doubt::OtherZero);
    are_sure(&all, &["30", "35"]);
}

/// Two views side by side. The second one is measured from its right end, and no line is found at its zero.
fn one_zero_found(first: &[(&str, f64)]) -> Sizes {
    let second = [
        ("150", 130.0),
        ("107.5", 215.0),
        ("50", 330.0),
        ("20", 390.0),
    ];
    let views = plate(LEFT, LOW, 100.0, 100.0) + &plate(LEFT + 130.0, LOW, 300.0, 100.0);
    let rows = row(&[("0", 0.0)]) + &row(first) + &row(&second);
    let all = read_in(Unit::Mm, &(views + &rows));
    for text in ["150", "50", "20"] {
        assert_eq!(one(&all, text).fits, Some(false), "{:?}", one(&all, text));
    }
    all
}

#[test]
fn a_number_that_fits_a_zero_that_was_not_found_asks() {
    asks(&one_zero_found(&[]), "107.5", Doubt::TwoZeros);
}

#[test]
fn it_asks_also_when_the_others_at_that_zero_are_no_majority() {
    let first = [("10", 20.0), ("22", 44.0), ("31", 62.0), ("42", 84.0)];
    let all = one_zero_found(&first);
    asks(&all, "107.5", Doubt::TwoZeros);
    are_sure(&all, &["10", "22", "31", "42"]);
}

#[test]
fn a_number_asks_when_most_of_its_row_say_that_the_zero_is_elsewhere() {
    asks(&one_zero_found(&[("40", 80.0)]), "40", Doubt::OtherZero);
}

#[test]
fn a_number_that_fits_at_two_pieces_of_its_line_asks() {
    // The line steps aside. Its foot is 50 from the zero of the first view, and its upper piece is 50 from that of the second one.
    let step = [[100.0, 4.0], [100.0, 14.0], [130.0, 24.0], [130.0, 34.0]];
    let zeros = row(&[("0", 0.0), ("0", NEXT)]);
    let views = plate(LEFT, LOW, 330.0, 100.0);
    let all = read_in(Unit::Mm, &(views + &zeros + &above("50", &step)));
    asks(&all, "50", Doubt::TwoZeros);
    at(&all, "50", 0, [LEFT, LEFT + 100.0]);
}

/// The 150 and the 115 are measured from the zero at the right end. The 140 leads over both to the zero at the left end, which it fits by
/// chance.
const CROSSED: [(&str, f64); 3] = [("150", 130.0), ("115", 200.0), ("140", 280.0)];

#[test]
fn a_zero_of_another_row_does_not_silence_a_number_on_the_way() {
    let own = row(&[("0", 0.0), ("20", 40.0), ("0", 430.0)]) + &row(&CROSSED);
    let near = low(&[("0", 300.0), ("40", 380.0)]);
    let far = low(&[("0", 420.0), ("145", 130.0)]);
    let third = high(&[("0", 310.0), ("40", 390.0)]);
    for more in ["", &near, &far, &third, &(far.clone() + &third)] {
        let view = plate(LEFT, LOW, 430.0, 100.0);
        let all = read_in(Unit::Mm, &(view + &own + more));
        asks(&all, "140", Doubt::OtherZero);
        are_sure(&all, &["20"]);
    }
}

#[test]
fn nor_does_it_up_and_down() {
    let own = [
        ("0", 0.0),
        ("20", 40.0),
        ("50", 115.0),
        ("32.5", 150.0),
        ("85", 170.0),
        ("0", 215.0),
    ];
    for more in ["", &right(200.0, &[("0", 190.0), ("30", 130.0)])] {
        let view = plate(LEFT, LOW, 200.0, 215.0);
        let all = read_in(Unit::Mm, &(view + &side(&own) + more));
        asks(&all, "85", Doubt::OtherZero);
        are_sure(&all, &["20"]);
    }
}

#[test]
fn nor_does_it_when_the_row_has_no_zero_of_its_own() {
    // The numbers stand below, both of their zeros above, and the one at 300 in a third row.
    let rows = row(&[("0", 0.0), ("20", 40.0), ("0", 430.0)]) + &low(&CROSSED);
    for more in ["", &high(&[("0", 300.0), ("40", 380.0)])] {
        let view = plate(LEFT, LOW, 430.0, 100.0);
        let all = read_in(Unit::Mm, &(view + &rows + more));
        asks(&all, "140", Doubt::OtherZero);
        are_sure(&all, &["20"]);
    }
}

/// Whole millimetres, each 0.45 mm beside its place, and a row below that is exact.
const ROUNDED: [(&str, f64); 3] = [("150", 300.9), ("180", 360.9), ("220", 440.9)];

#[test]
fn a_place_within_the_slip_of_its_numbers_is_the_same_zero() {
    let exact = [
        ("60", 120.0),
        ("85", 170.0),
        ("110", 220.0),
        ("135", 270.0),
        ("165", 330.0),
        ("200", 400.0),
    ];
    // The zero stands in the row of these numbers, or only in the one below.
    for own in [row(&[("0", 0.0)]), String::new()] {
        let rows = own + &row(&ROUNDED) + &low(&[("0", 0.0)]) + &low(&exact);
        let view = plate(LEFT, LOW, 441.0, 100.0);
        let all = read_in(Unit::Mm, &(view + &rows));
        are_sure(&all, &["150", "180", "220", "60", "110", "200"]);
        at(&all, "150", 0, [LEFT, LEFT + 300.9]);
    }
}

#[test]
fn a_place_that_one_of_its_numbers_does_not_find_at_the_zero_is_another_one() {
    // The 100 fits the zero at the right end. It fits the place that the others say too, but not the zero at the left end.
    let numbers = [
        ("0", 0.0),
        ("75", 150.9),
        ("80", 160.9),
        ("90", 180.9),
        ("100", 201.5),
        ("0", 401.5),
    ];
    let view = plate(LEFT, LOW, 401.5, 100.0);
    let all = read_in(Unit::Mm, &(view + &row(&numbers)));
    asks(&all, "100", Doubt::TwoZeros);
}
