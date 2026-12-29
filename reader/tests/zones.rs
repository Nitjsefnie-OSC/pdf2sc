//! What stands at the edge of a sheet: the zone numbers of a frame that lies anywhere on the paper are no sizes, and a size
//! between its own arrows is one (#201). Original code.

mod common;

use common::drawn::{one, others_are_sure, read};
use common::text;
use pdf2sc_reader::sizes::Why;

fn row(numbers: &[&str], step: f64) -> String {
    let all = numbers.iter().enumerate();
    all.map(|(i, n)| text(n, 80.0 + step * i as f64, 140.0))
        .collect()
}

#[test]
fn zone_numbers_in_the_middle_of_the_paper_are_no_sizes() {
    for numbers in [["1", "2", "3", "4", "5"], ["8", "7", "6", "5", "4"]] {
        let all = read(&row(&numbers, 60.0));
        others_are_sure(&all);
        assert_eq!(all.sizes.len(), 2, "{all:#?}");
        let zones = all.left.iter().filter(|l| l.why == Why::Zone);
        assert_eq!(zones.count(), 5);
    }
}

/// Three numbers, others than the next ones, or no equal steps: a person is shown each of them.
#[test]
fn numbers_that_only_stand_in_a_row_are_shown() {
    let uneven: String = [("1", 80.0), ("2", 120.0), ("3", 220.0), ("4", 280.0)]
        .map(|(n, x)| text(n, x, 140.0))
        .concat();
    for (more, content) in [
        (3, row(&["1", "2", "3"], 60.0)),
        (4, row(&["2", "4", "6", "8"], 60.0)),
        (4, uneven),
    ] {
        let all = read(&content);
        assert_eq!(all.sizes.len(), 2 + more, "{all:#?}");
    }
}

/// The number of an overall length often stands closer to the edge of the paper than any frame would.
#[test]
fn a_size_in_the_gap_of_its_line_is_no_zone() {
    let (y, left, right) = (392.0, 60.0, 200.0);
    let head = |x: f64, foot: f64| {
        let (a, b) = (y + 1.2, y - 1.2);
        format!("{x} {y} m {foot} {a} l {foot} {b} l f\n")
    };
    let line = format!("{left} {y} m 115 {y} l S\n145 {y} m {right} {y} l S\n");
    let ends: String = [left, right]
        .map(|x| format!("{x} 372 m {x} 396 l S\n"))
        .concat();
    let heads = head(left, left + 7.0) + &head(right, right - 7.0);
    let all = read(&(line + &ends + &heads + &text("70", 124.0, y - 3.5)));
    let size = one(&all, "70");
    assert!(size.sure(), "{:?}", size.doubts);
}
