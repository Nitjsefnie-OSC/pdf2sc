//! Which zero a number of a row is measured from (#370), when more than one fits it or the one that fits is not likely its own. Two
//! views side by side have their numbers at one level: that is one row with two zeros. Original code.

mod common;

use common::zero::{LEFT, LOW, above, at, plate, read_in, row};
use pdf2sc_reader::sizes::{Doubt, Size, Sizes, Unit};

/// Where the second view begins, from the first one.
const NEXT: f64 = 230.0;

/// Two views side by side, of 80 and 50 mm, each with a zero at its left end, and one more number in their row.
fn two_views(more: (&str, f64)) -> Sizes {
    let numbers = [
        ("0", 0.0),
        ("80", 160.0),
        ("0", NEXT),
        ("15", NEXT + 30.0),
        ("50", NEXT + 100.0),
        more,
    ];
    let views = plate(LEFT, LOW, 160.0, 100.0) + &plate(LEFT + NEXT, LOW, 100.0, 100.0);
    read_in(Unit::Mm, &(views + &row(&numbers)))
}

/// The size with this text, after a look at the others: all of them are sure.
fn alone<'a>(all: &'a Sizes, text: &str) -> &'a Size {
    let (its, others): (Vec<&Size>, Vec<&Size>) = all.sizes.iter().partition(|s| s.text == text);
    assert!(others.iter().all(|s| s.sure()), "{all:#?}");
    assert_eq!((its.len(), others.len()), (1, 3), "{all:#?}");
    its[0]
}

#[test]
fn a_number_midway_between_two_zeros_asks() {
    // A little beside the middle one zero is nearer by a hair, and the other one still fits.
    for off in [0.0, 0.2, -0.2] {
        let all = two_views(("57.5", NEXT / 2.0 + off));
        let size = alone(&all, "57.5");
        assert!(size.doubts.contains(&Doubt::TwoZeros), "{size:?}");
    }
}

#[test]
fn a_number_that_fits_only_its_own_zero_is_sure() {
    // It is nearer to the zero of the next view than to its own.
    let all = two_views(("70", 140.0));
    assert!(alone(&all, "70").sure());
    at(&all, "70", 0, [LEFT, LEFT + 140.0]);
}

#[test]
fn a_number_that_fits_the_zero_of_the_next_view_asks() {
    // It stands behind its own zero, seen from the one that it fits.
    let all = two_views(("140", NEXT + 50.0));
    let size = alone(&all, "140");
    assert!(size.doubts.contains(&Doubt::OtherZero), "{size:?}");
    // This one and the 80 pass over each other, each on its way to another zero: nobody knows which of them is right.
    let all = two_views(("90", 50.0));
    for size in &all.sizes {
        let asks = size.doubts.contains(&Doubt::OtherZero);
        assert_eq!(asks, ["90", "80"].contains(&size.text.as_str()), "{size:?}");
        assert_eq!(size.sure(), !asks, "{size:?}");
    }
}

/// A view with a row from its left end above it, and numbers below it that have no zero.
fn below(numbers: &[(&str, f64)]) -> Sizes {
    let one = |(said, x): &(&str, f64)| above(said, &[[*x, -104.0], [*x, -134.0]]);
    let low: String = numbers.iter().map(one).collect();
    let high = row(&[("0", 0.0), ("100", 200.0)]);
    read_in(Unit::Mm, &(plate(LEFT, LOW, 200.0, 100.0) + &high + &low))
}

#[test]
fn a_number_that_fits_the_zero_of_another_row_by_chance_asks() {
    // The row below is measured from the right end. The 22 at 44 points fits the zero above, and not that of its own row.
    let row = [("10", 180.0), ("35", 130.0), ("65", 70.0)];
    let all = below(&[row[0], row[1], row[2], ("22", 44.0)]);
    let size = all.sizes.iter().find(|s| s.text == "22").expect("22");
    assert!(size.doubts.contains(&Doubt::OtherZero), "{size:?}");
    for (text, x) in row {
        let size = at(&all, text, 0, [LEFT + x, LEFT + 200.0]);
        assert!(size.doubts.contains(&Doubt::ZeroPlaced), "{size:?}");
    }
}

#[test]
fn a_row_that_agrees_with_the_zero_across_is_sure() {
    let all = below(&[("40", 80.0), ("55", 110.0), ("80", 160.0)]);
    assert_eq!(all.sizes.len(), 4, "{all:#?}");
    assert!(all.sizes.iter().all(|s| s.sure()), "{all:#?}");
    at(&all, "55", 0, [LEFT, LEFT + 110.0]);
}
