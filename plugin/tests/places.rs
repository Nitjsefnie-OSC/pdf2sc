//! Fault-catching tests for `plugin/src/build/places.rs` (slice 7, #328). Every drawing is made up and its right answer
//! is worked out by hand.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down};
use pdf2sc_plugin::build::places::NO_SIZE;
use pdf2sc_plugin::build::plan::plan;

/// A stepped plate (60 x 40 x 10 mm, 2 points per mm) whose front view spans x = 100..220 (middle x = 160) and
/// y = 100..180 (middle y = 140), with a corner notch cut at x = 150, y = 130.
fn stepped_plate(give_step_x: bool, give_step_y: bool) -> Drawing {
    let mut d = Drawing::new();
    // Front view: L-shaped outline with a notch cut out of the top-left corner from (100, 130) to (150, 100).
    let front = [
        [150.0, 100.0, 220.0, 100.0],
        [220.0, 100.0, 220.0, 180.0],
        [220.0, 180.0, 100.0, 180.0],
        [100.0, 180.0, 100.0, 130.0],
        [100.0, 130.0, 150.0, 130.0],
        [150.0, 130.0, 150.0, 100.0],
    ];
    d.solid.extend(front);
    // Right view: 10 mm thick (20 pt wide) at x = 280..300, y = 100..180, with the horizontal step edge at y = 130.
    d.solid.extend(box_of(280.0, 100.0, 300.0, 180.0));
    d.solid.push([280.0, 130.0, 300.0, 130.0]);

    // Overall width (60 mm), height (40 mm), thickness (10 mm).
    d.sizes.push(across(60.0, 100.0, 220.0, 210.0));
    d.sizes.push(down(40.0, 100.0, 180.0, 70.0));
    d.sizes.push(across(10.0, 280.0, 300.0, 210.0));
    if give_step_x {
        d.sizes.push(across(25.0, 100.0, 150.0, 80.0));
    }
    if give_step_y {
        d.sizes.push(down(15.0, 100.0, 130.0, 250.0));
    }
    d
}

/// `plugin/src/build/places.rs` (`Solver::gap`): when a straight wall of a view has no size, the gap indicator runs from
/// the nearer known edge of that view to the unsized wall, through the middle of the view on the other axis.
///
/// Hand-worked answer for the front view spanning x = 100..220 (middle 160), y = 100..180 (middle 140):
/// - Missing the vertical step wall at x = 150 (nearer to left edge x = 100 than right edge x = 220):
///   `gap.from == [100.0, 140.0]`, `gap.to == [150.0, 140.0]`.
/// - Missing the horizontal step wall at y = 130 (nearer to upper edge y = 100 than lower edge y = 180):
///   `gap.from == [160.0, 100.0]`, `gap.to == [160.0, 130.0]`.
#[test]
fn missing_wall_gap_runs_through_the_middle_of_its_view() {
    for (give_x, give_y, want_from, want_to, case) in [
        (
            false,
            true,
            [100.0, 140.0],
            [150.0, 140.0],
            "missing x wall",
        ),
        (
            true,
            false,
            [160.0, 100.0],
            [160.0, 130.0],
            "missing y wall",
        ),
    ] {
        let file = stepped_plate(give_x, give_y).file();
        let parsed = pdf2sc_plugin::file::read(file.to_string().as_bytes())
            .ok()
            .unwrap();
        let Err(err) = plan(&parsed) else {
            panic!("{case}: expected missing size");
        };
        assert_eq!(err.rule, NO_SIZE, "{case}: {err:?}");
        let gap = err
            .gap
            .as_ref()
            .unwrap_or_else(|| panic!("{case}: missing gap in {err:?}"));
        assert_eq!(gap.from, want_from, "{case}: wrong gap.from in {gap:?}");
        assert_eq!(gap.to, want_to, "{case}: wrong gap.to in {gap:?}");
    }
}
