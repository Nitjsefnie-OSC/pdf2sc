//! Sizes from one zero edge (#370): a row of numbers, each at the end of a thin line without arrows, and each says how far its place
//! is from the place with the 0. What only looks like such a row stands in zero_edge_not.rs. Original code.

mod common;

use common::zero::{LEFT, LOW, above, at, left, plate, read_in, row, side};
use pdf2sc_reader::sizes::{Doubt, Kind, Sizes, Unit, Why};

fn mm(more: &str) -> Sizes {
    read_in(Unit::Mm, more)
}

/// The numbers of a plate that is 100 wide and 50 high, 2 points for 1 mm.
fn both_rows() -> String {
    plate(LEFT, LOW, 200.0, 100.0)
        + &row(&[("0", 0.0), ("10", 20.0), ("35", 70.0), ("100", 200.0)])
        + &side(&[("0", 0.0), ("12", 24.0), ("50", 100.0)])
}

#[test]
fn each_number_of_a_row_is_measured_from_the_zero() {
    let all = mm(&both_rows());
    assert_eq!(all.sizes.len(), 5, "{all:#?}");
    for (text, long) in [("10", 20.0), ("35", 70.0), ("100", 200.0)] {
        at(&all, text, 0, [LEFT, LEFT + long]);
    }
    for (text, long) in [("12", 24.0), ("50", 100.0)] {
        at(&all, text, 1, [400.0 - LOW, 400.0 - LOW - long]);
    }
    assert!(all.sizes.iter().all(|s| s.sure()), "{all:#?}");
}

#[test]
fn the_zero_is_a_place_and_no_size() {
    let all = mm(&both_rows());
    assert!(all.sizes.iter().all(|s| s.value != Some(0.0)));
    let zeros = all.left.iter().filter(|l| l.why == Why::Nil);
    assert_eq!(zeros.count(), 2, "{:#?}", all.left);
}

#[test]
fn a_row_in_inch() {
    // 100 points are 1 inch.
    let more = plate(LEFT, LOW, 200.0, 100.0)
        + &row(&[
            (".000", 0.0),
            (".250", 25.0),
            ("1.125", 112.5),
            ("2.000", 200.0),
        ])
        + &side(&[(".000", 0.0), (".375", 37.5), ("1.000", 100.0)]);
    let all = read_in(Unit::Inch, &more);
    assert_eq!(all.sizes.len(), 5, "{all:#?}");
    at(&all, ".250", 0, [LEFT, LEFT + 25.0]);
    at(&all, "1.125", 0, [LEFT, LEFT + 112.5]);
    at(&all, "2.000", 0, [LEFT, LEFT + 200.0]);
    at(&all, ".375", 1, [400.0 - LOW, 400.0 - LOW - 37.5]);
    assert!(all.sizes.iter().all(|s| s.sure()), "{all:#?}");
}

#[test]
fn a_zero_inside_of_the_row() {
    for minus in ["", "-"] {
        let (a, b) = (format!("{minus}40"), format!("{minus}15"));
        let numbers = [
            (a.as_str(), 0.0),
            (b.as_str(), 50.0),
            ("0", 80.0),
            ("22", 124.0),
            ("60", 200.0),
        ];
        let all = mm(&(plate(LEFT, LOW, 200.0, 100.0) + &row(&numbers)));
        assert_eq!(all.sizes.len(), 4, "{all:#?}");
        let zero = LEFT + 80.0;
        for (value, x) in [(40.0, 0.0), (15.0, 50.0), (22.0, 124.0), (60.0, 200.0)] {
            let size = all.sizes.iter().find(|s| s.value == Some(value));
            let size = size.unwrap_or_else(|| panic!("no {value}: {all:#?}"));
            let mut ends: Vec<f64> = size.points.iter().map(|p| p[0]).collect();
            ends.sort_by(f64::total_cmp);
            let mut want = [zero, LEFT + x];
            want.sort_by(f64::total_cmp);
            assert!(
                ends.len() == 2
                    && (ends[0] - want[0]).abs() < 0.3
                    && (ends[1] - want[1]).abs() < 0.3,
                "{size:?}"
            );
            assert!(size.sure(), "{size:?}");
        }
    }
}

#[test]
fn lines_that_step_aside_measure_where_they_end_at_the_part() {
    // 30 and 33 stand 6 points apart: the line of the second one steps aside, by one slanted piece.
    let more = plate(LEFT, LOW, 200.0, 100.0)
        + &row(&[("0", 0.0), ("30", 60.0), ("100", 200.0)])
        + &above(
            "33",
            &[[66.0, 4.0], [66.0, 12.0], [76.0, 22.0], [76.0, 34.0]],
        );
    let all = mm(&more);
    assert_eq!(all.sizes.len(), 3, "{all:#?}");
    at(&all, "33", 0, [LEFT, LEFT + 66.0]);
    at(&all, "30", 0, [LEFT, LEFT + 60.0]);
    assert!(all.sizes.iter().all(|s| s.sure()), "{all:#?}");
}

#[test]
fn a_line_that_runs_through_the_view_to_a_hole() {
    let more = plate(LEFT, LOW, 200.0, 100.0)
        + &common::drawn::round(LEFT + 60.0, LOW + 40.0, 10.0)
        + &row(&[("0", 0.0), ("100", 200.0)])
        + &above("30", &[[60.0, -45.0], [60.0, 34.0]])
        + &side(&[("0", 0.0), ("50", 100.0)])
        + &left("20", &[[45.0, 40.0], [-34.0, 40.0]]);
    let all = mm(&more);
    assert_eq!(all.sizes.len(), 4, "{all:#?}");
    at(&all, "30", 0, [LEFT, LEFT + 60.0]);
    at(&all, "20", 1, [400.0 - LOW, 400.0 - LOW - 40.0]);
    assert!(all.sizes.iter().all(|s| s.sure()), "{all:#?}");
}

#[test]
fn each_view_has_its_own_zero() {
    let second = 230.0;
    let more = plate(LEFT, LOW, 160.0, 100.0)
        + &plate(LEFT + second, LOW, 100.0, 100.0)
        + &row(&[("0", 0.0), ("25", 50.0), ("80", 160.0)])
        + &row(&[("0", second), ("15", second + 30.0), ("50", second + 100.0)]);
    let all = mm(&more);
    assert_eq!(all.sizes.len(), 4, "{all:#?}");
    at(&all, "25", 0, [LEFT, LEFT + 50.0]);
    at(&all, "15", 0, [LEFT + second, LEFT + second + 30.0]);
    at(&all, "50", 0, [LEFT + second, LEFT + second + 100.0]);
    assert!(all.sizes.iter().all(|s| s.sure()), "{all:#?}");
}

#[test]
fn a_row_that_goes_on_below_the_view_has_the_same_zero() {
    let more = plate(LEFT, LOW, 200.0, 100.0)
        + &row(&[("0", 0.0), ("35", 70.0), ("100", 200.0)])
        + &above("45", &[[90.0, -104.0], [90.0, -134.0]]);
    let all = mm(&more);
    at(&all, "45", 0, [LEFT, LEFT + 90.0]);
    assert!(all.sizes.iter().all(|s| s.sure()), "{all:#?}");
}

#[test]
fn a_number_that_does_not_fit_is_marked_and_the_others_stay() {
    let more = plate(LEFT, LOW, 200.0, 100.0)
        + &row(&[
            ("0", 0.0),
            ("10", 20.0),
            ("38", 70.0),
            ("60", 120.0),
            ("100", 200.0),
        ]);
    let all = mm(&more);
    assert_eq!(all.sizes.len(), 4, "{all:#?}");
    let odd = all.sizes.iter().find(|s| s.text == "38").expect("38");
    assert_eq!(odd.fits, Some(false));
    assert!(odd.doubts.contains(&Doubt::DoesNotFit), "{odd:?}");
    assert!(
        all.sizes
            .iter()
            .filter(|s| s.text != "38")
            .all(|s| s.sure()),
        "{all:#?}"
    );
}

#[test]
fn numbers_without_a_line_at_the_zero_place_it_with_a_mark() {
    let numbers = [("10", 20.0), ("35", 70.0), ("60", 120.0), ("100", 200.0)];
    let more = plate(LEFT, LOW, 200.0, 100.0) + &row(&numbers);
    let all = mm(&more);
    assert_eq!(all.sizes.len(), 4, "{all:#?}");
    for (text, x) in numbers {
        let size = at(&all, text, 0, [LEFT, LEFT + x]);
        assert!(size.doubts.contains(&Doubt::ZeroPlaced), "{size:?}");
    }
}

#[test]
fn a_count_a_tolerance_and_a_diameter_keep_their_meaning() {
    let more = plate(LEFT, LOW, 200.0, 100.0)
        + &row(&[
            ("0", 0.0),
            ("2X 20", 40.0),
            ("60 \\2610.1", 120.0),
            ("100", 200.0),
        ])
        + &common::drawn::leader("\\33010", LEFT + 220.0, LOW + 40.0, 10.0);
    let all = mm(&more);
    let find = |v: f64| {
        all.sizes
            .iter()
            .find(|s| s.value == Some(v))
            .expect("a size")
    };
    let twice = find(20.0);
    // Two places are at 20: no length of 20 is there twice.
    assert_eq!((twice.count, twice.counted), (1, false));
    assert_eq!(twice.words, ["2 places from the zero"]);
    assert_eq!(twice.points.len(), 2);
    assert!(twice.sure() && twice.from_zero, "{twice:?}");
    let limits = find(60.0).tolerance.expect("limits");
    assert_eq!((limits.upper, limits.lower), (0.1, -0.1));
    let hole = find(10.0);
    assert_eq!((hole.kind, hole.points.len()), (Kind::Diameter, 3));
    assert!(!hole.from_zero, "{hole:?}");
}

#[test]
fn a_row_says_the_scale_by_itself() {
    let more = common::text("ALL DIMENSIONS IN MM", 60.0, 60.0) + &both_rows();
    let all = common::drawn::sizes_of(&common::with(&more));
    assert_eq!(all.sizes.len(), 5, "{all:#?}");
    assert!((all.scale.per_point.expect("a scale") - 0.5).abs() < 0.002);
    assert!(all.sizes.iter().all(|s| s.sure()), "{all:#?}");
}

#[test]
fn a_zero_at_a_centre_line_of_dashes() {
    // The line begins with a short dash, and its long dashes run through the view. The sign of a centre line can stand before the 0.
    for said in ["0", "CL 0"] {
        let dashes: String = [[34.0, 32.5], [29.0, 27.0], [23.0, 3.0], [-1.0, -3.0]]
            .iter()
            .map(|[a, b]| format!("220 {} m 220 {} l S\n", LOW + 100.0 + a, LOW + 100.0 + b))
            .collect();
        let zero = format!(
            "BT /F1 10 Tf 0 1 -1 0 223.5 {} Tm ({said}) Tj ET\n",
            LOW + 137.0
        );
        let numbers = [("50", 0.0), ("30", 160.0), ("44", 188.0)];
        // Also behind a number, on another centre line.
        let more = above("20 CL", &[[60.0, 4.0], [60.0, 34.0]]);
        let all = mm(&(plate(LEFT, LOW, 200.0, 100.0) + &row(&numbers) + &dashes + &zero + &more));
        assert_eq!(all.sizes.len(), 4, "{said}: {all:#?}");
        for (text, x) in numbers {
            assert!(at(&all, text, 0, [220.0, LEFT + x]).sure(), "{said}");
        }
        assert!(all.sizes.iter().any(|s| s.value == Some(20.0) && s.sure()));
    }
}

#[test]
fn a_short_line_counts_when_its_number_fits() {
    let short = |said: &str, x: f64| above(said, &[[x, 29.0], [x, 34.0]]);
    let more = plate(LEFT, LOW, 200.0, 100.0) + &row(&[("0", 0.0), ("100", 200.0)]);
    let all = mm(&(more + &short("10", 20.0) + &short("70", 170.0)));
    assert!(at(&all, "10", 0, [LEFT, LEFT + 20.0]).sure());
    // This one is 85 on the paper: its line is too short to say that it is one.
    let odd = all.sizes.iter().find(|s| s.text == "70").expect("70");
    assert!(odd.points.is_empty() && !odd.sure(), "{odd:?}");
}
