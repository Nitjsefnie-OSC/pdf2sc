//! Slice 8 (#315): the scale that the most ties fit, a number that is not as long as its line, and sizes that disagree with
//! each other. Each test draws a small made-up view at 2 points for one unit.
//! Provenance: original code.

mod common;

use common::{Pad, doubts, plate};
use pdf2sc_sheet::What;
use pdf2sc_ties::{STEPS, solve};

#[test]
fn one_size_alone_fits_its_own_line_and_proves_nothing() {
    let mut pad = Pad::new();
    pad.view([100.0, 100.0, 220.0, 180.0], &[]);
    let only = pad.size(0, [100.0, 220.0], 180.0, 200.0, "60", 60.0);
    let solved = solve(&pad.sheet, STEPS).unwrap();
    assert_eq!(doubts(&solved.ties[only]), ["no-scale"]);
    assert_eq!(solved.ties[only].value().fits, None);
    assert_eq!(doubts(&solved.scales[0]), ["no-scale"]);
    // When the sheet names its scale, one size is enough.
    pad.sheet.said = vec![2.0, 2.0 / 25.4];
    let solved = solve(&pad.sheet, STEPS).unwrap();
    assert!(solved.ties[only].is_sure() && solved.scales[0].is_sure());
}

#[test]
fn a_number_that_is_not_as_long_as_its_line_is_marked_with_what_the_line_says() {
    let (mut pad, numbers) = plate();
    // The height was read as 48.
    let mut wrong = pad.sheet.numbers[numbers[3]].value().clone();
    wrong.reading.value = Some(48.0);
    pad.sheet.numbers[numbers[3]] = pdf2sc_sheet::Claim::only(wrong);
    let solved = solve(&pad.sheet, STEPS).unwrap();
    let tie = &solved.ties[numbers[3]];
    assert_eq!(tie.value().fits, Some(false));
    assert_eq!(doubts(tie), ["not-as-long"]);
    let says = match &tie.doubts()[0].what {
        What::Doubt(pdf2sc_ties::Doubt::NotAsLong { line_says }) => *line_says,
        _ => 0.0,
    };
    assert!((says - 40.0).abs() < 0.2);
    // The other three stay sure.
    assert!(numbers[..3].iter().all(|n| solved.ties[*n].is_sure()));
}

#[test]
fn a_row_that_does_not_add_up_is_marked_at_each_of_its_sizes() {
    // 25 and 35 under 70: nothing says which of the three is wrong. Each has its own line, so each one stands.
    let mut pad = Pad::new();
    pad.view([100.0, 100.0, 220.0, 180.0], &[]);
    let a = pad.size(0, [100.0, 150.0], 180.0, 200.0, "25", 25.0);
    let b = pad.size(0, [150.0, 220.0], 180.0, 200.0, "35", 35.0);
    let all = pad.size(0, [100.0, 220.0], 180.0, 220.0, "70", 70.0);
    let high = pad.size(1, [100.0, 180.0], 100.0, 80.0, "40", 40.0);
    let solved = solve(&pad.sheet, STEPS).unwrap();
    for n in [a, b, all] {
        assert!(
            doubts(&solved.ties[n]).contains(&"row-off"),
            "{n}: {:?}",
            doubts(&solved.ties[n])
        );
    }
    // The number over all is also not as long as its line, and it alone.
    assert_eq!(doubts(&solved.ties[all]), ["not-as-long", "row-off"]);
    assert!(solved.ties[high].is_sure());
}

/// A row under the size over all of it, drawn at two points for one unit, and a height. Gives the doubts of the row, those of
/// the size over all last. `long`: how long each member is drawn, in units.
fn row_under(members: &[&str], long: f64, all: &str) -> Vec<Vec<&'static str>> {
    let mut pad = Pad::new();
    let end = 100.0 + 2.0 * long * members.len() as f64;
    pad.view([100.0, 100.0, end, 180.0], &[]);
    let mut numbers = Vec::new();
    for (i, words) in members.iter().enumerate() {
        let at = 100.0 + 2.0 * long * i as f64;
        let value = words.parse().unwrap();
        numbers.push(pad.size(0, [at, at + 2.0 * long], 180.0, 200.0, words, value));
    }
    let value = all.parse().unwrap();
    numbers.push(pad.size(0, [100.0, end], 180.0, 220.0, all, value));
    pad.size(1, [100.0, 180.0], 100.0, 80.0, "40", 40.0);
    let solved = solve(&pad.sheet, STEPS).unwrap();
    numbers.iter().map(|n| doubts(&solved.ties[*n])).collect()
}

#[test]
fn a_rounded_row_has_a_mark_and_never_passes_in_silence() {
    // The rule: https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8198681222, and for whole numbers
    // https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8199953700
    let third = 100.0 / 3.0;
    let decimals = row_under(&["33.33"; 3], third, "100");
    assert!(decimals[..3].iter().all(Vec::is_empty), "{decimals:?}");
    assert_eq!(decimals[3], ["row-rounded"]);
    for marks in row_under(&["33"; 3], third, "100") {
        assert_eq!(marks, ["row-rounded"]);
    }
    // A whole last digit for each member is no rounding any more, and two sizes are no such row.
    for marks in row_under(&["33"; 3], 34.0, "102") {
        assert!(marks.contains(&"row-off"), "{marks:?}");
    }
    for marks in row_under(&["33.3"; 2], 33.35, "66.7") {
        assert_eq!(marks, ["row-off"]);
    }
    // A row that adds up has none.
    let right = row_under(&["33.3"; 3], 33.3, "99.9");
    assert!(right.iter().all(Vec::is_empty), "{right:?}");
}

#[test]
fn the_same_edges_with_another_number_in_the_view_below_are_marked() {
    let mut pad = Pad::new();
    pad.view([100.0, 100.0, 220.0, 180.0], &[1]);
    pad.view([100.0, 300.0, 220.0, 340.0], &[0]);
    let above = pad.size(0, [100.0, 220.0], 180.0, 200.0, "60", 60.0);
    let below = pad.size(0, [100.0, 220.0], 340.0, 360.0, "62", 62.0);
    pad.size(1, [100.0, 180.0], 100.0, 80.0, "40", 40.0);
    let solved = solve(&pad.sheet, STEPS).unwrap();
    assert!(doubts(&solved.ties[above]).contains(&"other-view"));
    assert!(doubts(&solved.ties[below]).contains(&"other-view"));
    assert!(doubts(&solved.ties[below]).contains(&"not-as-long"));
}

#[test]
fn two_sizes_for_one_place_that_differ_a_little_are_marked_too() {
    // docs/decisions/301-sanity.md: however little. 60 and 60.4 are no rounding of each other that nobody has to see.
    let mut pad = Pad::new();
    pad.view([100.0, 100.0, 220.0, 180.0], &[1]);
    pad.view([100.0, 300.0, 220.0, 340.0], &[0]);
    let above = pad.size(0, [100.0, 220.0], 180.0, 200.0, "60", 60.0);
    let below = pad.size(0, [100.0, 220.0], 340.0, 360.0, "60.4", 60.4);
    pad.size(1, [100.0, 180.0], 100.0, 80.0, "40", 40.0);
    let solved = solve(&pad.sheet, STEPS).unwrap();
    for n in [above, below] {
        assert_eq!(doubts(&solved.ties[n]), ["other-view"]);
    }
}

#[test]
fn two_sizes_for_the_same_edges_in_one_view_are_marked() {
    // docs/decisions/301-sanity.md: two sizes for one place that differ, however little, stay a question.
    let mut pad = Pad::new();
    pad.view([100.0, 100.0, 220.0, 180.0], &[]);
    let one = pad.size(0, [100.0, 220.0], 180.0, 200.0, "60", 60.0);
    let two = pad.size(0, [100.0, 220.0], 180.0, 220.0, "60.4", 60.4);
    pad.size(1, [100.0, 180.0], 100.0, 80.0, "40", 40.0);
    let solved = solve(&pad.sheet, STEPS).unwrap();
    for n in [one, two] {
        assert_eq!(doubts(&solved.ties[n]), ["same-edges"]);
    }
}

#[test]
fn a_long_row_is_added_up_too() {
    // 18 steps of 15 are 270, and 271 is within what can be seen at the line.
    for marks in row_under(&["15"; 18], 15.0, "271") {
        assert_eq!(marks, ["row-rounded"]);
    }
    let right = row_under(&["15"; 18], 15.0, "270");
    assert!(right.iter().all(Vec::is_empty), "{right:?}");
}

#[test]
fn a_row_with_too_many_ways_says_that_it_was_not_checked() {
    // Each of 11 steps is given over the view and under it: 2048 rows that all add up to the size over them.
    let mut pad = Pad::new();
    pad.view([100.0, 100.0, 430.0, 180.0], &[]);
    for i in 0..11 {
        let at = 100.0 + 30.0 * f64::from(i);
        pad.size(0, [at, at + 30.0], 180.0, 200.0, "15", 15.0);
        pad.size(0, [at, at + 30.0], 100.0, 80.0, "15", 15.0);
    }
    let all = pad.size(0, [100.0, 430.0], 180.0, 220.0, "165", 165.0);
    let solved = solve(&pad.sheet, STEPS).unwrap();
    assert_eq!(doubts(&solved.ties[all]), ["row-not-checked"]);
}
