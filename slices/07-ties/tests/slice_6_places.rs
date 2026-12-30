//! Slice 6 (#313): the places come from the marks alone. Dirt moves none, one without a number is handed on, and a page with
//! too many marks is refused. Each test draws a small made-up view at 2 points for one unit.
//! Provenance: original code.

mod common;

use common::{Pad, doubts, plate};
use pdf2sc_ties::{Pen, STEPS, Shape, solve};

#[test]
fn a_dimension_line_without_a_number_is_handed_on() {
    let (mut pad, numbers) = plate();
    pad.sheet.numbers.remove(numbers[3]);
    let solved = solve(&pad.sheet, STEPS).unwrap();
    assert_eq!(solved.bare.len(), 1);
    let lost = &solved.places[solved.bare[0]];
    assert_eq!(lost.tips.map(|t| t[1]), [100.0, 180.0]);
    assert!(solved.ties.iter().all(|t| t.is_sure()));
}

#[test]
fn a_spot_of_dirt_on_the_line_and_a_scratch_across_it_move_no_place() {
    let mut pad = Pad::new();
    pad.view([100.0, 100.0, 220.0, 180.0], &[]);
    let wide = pad.size(0, [100.0, 220.0], 180.0, 200.0, "60", 60.0);
    pad.size(1, [100.0, 180.0], 100.0, 80.0, "40", 40.0);
    // Two spots on the dimension line, one of them inside the left arrow, and a thin scratch through the right tip.
    for middle in [[101.5, 200.0], [190.0, 200.0]] {
        let turned = (0..8).map(|i| f64::from(i) * std::f64::consts::FRAC_PI_4);
        let points = turned.map(|a| [middle[0] + 0.7 * a.cos(), middle[1] + 0.7 * a.sin()]);
        pad.sheet.drawn.shapes.push(pdf2sc_ties::Shape {
            points: points.collect(),
            closed: true,
            filled: true,
        });
    }
    pad.line([110.0, 110.0], [238.0, 215.0], pdf2sc_ties::Pen::Thin);
    let solved = solve(&pad.sheet, STEPS).unwrap();
    let tie = &solved.ties[wide];
    assert!(tie.is_sure(), "{:?}", doubts(tie));
    let place = &solved.places[tie.value().span.unwrap()];
    let mut ends = [place.span.from, place.span.to];
    ends.sort_by(|a, b| a[0].total_cmp(&b[0]));
    assert_eq!(ends, [[100.0, 182.0], [220.0, 182.0]]);
}

#[test]
fn thousands_of_slashes_on_one_line_are_refused_and_take_no_minutes() {
    // Each two of them could be the ends of a size, and for each two all lines are looked at.
    let mut pad = Pad::new();
    pad.line([0.0, 500.0], [3000.0, 500.0], Pen::Thin);
    for i in 0..3000 {
        let x = f64::from(i);
        pad.line([x, 495.0], [x, 505.0], Pen::Thin);
        pad.line([x, 600.0], [x, 650.0], Pen::Thin);
        pad.sheet.drawn.shapes.push(Shape {
            points: vec![[x - 2.0, 502.0], [x + 2.0, 498.0]],
            closed: false,
            filled: false,
        });
    }
    let no = solve(&pad.sheet, STEPS).unwrap_err();
    assert!(no.0.contains("more arrows and lines"), "{}", no.0);
}
