//! Whose walls does another view show (#128)? They are those of a hole only when nothing else at the same height can have drawn
//! them: no other hole, slot, window, step or hidden edge. Else only the view of its end shows the hole, and it goes through
//! when nothing speaks against it (#201). All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, round};
use common::{asked, built, draw};
use pdf2sc_plugin::build::unseen::ONLY_END;
use std::f64::consts::{PI, TAU};

const X: f64 = 100.0;
const Y: f64 = 150.0;
const ALL: [f64; 3] = [0.3, 2.4, 4.5];

/// A plate of 80 x 40 x 10 mm, 3 points for a mm, with a hole of 6 mm at (160, 210) that no word says to go through. `walls`:
/// the heights of the dashed lines in the view from the right, from face to face.
fn plate(walls: &[f64]) -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(X, Y, X + 240.0, Y + 120.0));
    d.solid.extend(box_of(440.0, Y, 470.0, Y + 120.0));
    d.dashed
        .extend(walls.iter().map(|y| [440.0, *y, 470.0, *y]));
    d.sizes.extend([
        across(80.0, X, X + 240.0, 300.0),
        down(40.0, Y, Y + 120.0, 60.0),
        across(10.0, 440.0, 470.0, 300.0),
        across(20.0, X, 160.0, 130.0),
        down(20.0, Y, 210.0, 80.0),
    ]);
    hole(&mut d, 6.0, [160.0, 210.0], None);
    d
}

fn hole(d: &mut Drawing, wide: f64, at: [f64; 2], words: Option<&'static str>) {
    let r = 1.5 * wide;
    d.arcs.push([at[0], at[1], r, 0.0, TAU]);
    let mut one = round("diameter", wide, at, r, ALL);
    one.words = words;
    d.sizes.push(one);
}

#[test]
fn a_hole_with_walls_of_its_own_goes_through() {
    built(
        &plate(&[201.0, 219.0]).file(),
        "the view from the right shows its walls from face to face",
    );
    // Another hole at another height changes nothing.
    let mut d = plate(&[201.0, 219.0, 231.0, 249.0]);
    hole(&mut d, 6.0, [280.0, 240.0], Some("THRU"));
    d.sizes.push(across(60.0, X, 280.0, 120.0));
    d.sizes.push(down(30.0, Y, 240.0, 70.0));
    built(&d.file(), "shows its walls from face to face");
}

#[test]
fn a_window_as_high_as_the_hole_has_the_same_walls() {
    let mut d = plate(&[201.0, 219.0]);
    d.solid.extend(box_of(250.0, 201.0, 310.0, 219.0));
    d.sizes.extend([
        across(50.0, X, 250.0, 120.0),
        across(20.0, 250.0, 310.0, 120.0),
        down(17.0, Y, 201.0, 360.0),
        down(6.0, 201.0, 219.0, 360.0),
    ]);
    built(&d.file(), ONLY_END);
    // With the word it is built.
    d.sizes[5].words = Some("THRU");
    built(&d.file(), "window");
}

#[test]
fn a_slot_as_high_as_the_hole_has_the_same_walls() {
    let mut d = plate(&[201.0, 219.0]);
    d.solid
        .extend([[250.0, 201.0, 310.0, 201.0], [250.0, 219.0, 310.0, 219.0]]);
    d.arcs.push([250.0, 210.0, 9.0, PI / 2.0, PI]);
    d.arcs.push([310.0, 210.0, 9.0, 1.5 * PI, PI]);
    d.sizes.extend([
        across(50.0, X, 250.0, 120.0),
        across(20.0, 250.0, 310.0, 120.0),
        round("radius", 3.0, [250.0, 210.0], 9.0, [2.0, 3.0, 4.0]),
        round("radius", 3.0, [310.0, 210.0], 9.0, [5.2, 6.0, 7.0]),
    ]);
    built(&d.file(), ONLY_END);
    d.sizes[5].words = Some("THRU");
    built(&d.file(), "slot");
}

#[test]
fn one_wall_of_each_of_two_other_holes_is_no_hole() {
    let mut d = plate(&[165.0, 201.0, 219.0, 255.0]);
    hole(&mut d, 12.0, [250.0, 183.0], Some("THRU"));
    hole(&mut d, 12.0, [310.0, 237.0], Some("THRU"));
    d.sizes.extend([
        across(50.0, X, 250.0, 120.0),
        across(70.0, X, 310.0, 110.0),
        down(11.0, Y, 183.0, 360.0),
        down(29.0, Y, 237.0, 370.0),
    ]);
    built(&d.file(), ONLY_END);
    // Also when only one of its walls can be that of another hole.
    let mut one = plate(&[165.0, 201.0, 219.0]);
    hole(&mut one, 12.0, [250.0, 183.0], Some("THRU"));
    one.sizes.push(across(50.0, X, 250.0, 120.0));
    one.sizes.push(down(11.0, Y, 183.0, 360.0));
    built(&one.file(), ONLY_END);
    // A view from above has the walls of all three beside each other.
    one.solid.extend(box_of(X, 60.0, X + 240.0, 90.0));
    let upright = [151.0, 169.0, 232.0, 268.0];
    one.dashed.extend(upright.map(|x| [x, 60.0, x, 90.0]));
    built(&one.file(), "the view from above shows its walls");
}

#[test]
fn a_step_of_the_outline_has_a_wall_there_too() {
    // The upper left corner is cut out down to the upper wall of the hole.
    let mut d = plate(&[201.0, 219.0]);
    d.solid.splice(
        0..4,
        [
            [130.0, Y, X + 240.0, Y],
            [X + 240.0, Y, X + 240.0, Y + 120.0],
            [X + 240.0, Y + 120.0, X, Y + 120.0],
            [X, Y + 120.0, X, 201.0],
            [X, 201.0, 130.0, 201.0],
            [130.0, 201.0, 130.0, Y],
        ],
    );
    d.sizes[4] = down(20.0, 210.0, Y + 120.0, 80.0);
    d.sizes.push(down(23.0, 201.0, Y + 120.0, 70.0));
    d.sizes.push(across(10.0, X, 130.0, 120.0));
    built(&d.file(), ONLY_END);
}

#[test]
fn the_two_walls_of_another_thread_are_not_those_of_this_one() {
    // Both M6 at one height, 5 mm drilled and 6 outside, and only one of them says THRU.
    let mut d = plate(&[]);
    d.arcs.clear();
    d.sizes.truncate(5);
    for x in [160.0, 280.0] {
        d.arcs.push([x, 210.0, 7.5, 0.0, TAU]);
    }
    for off in [7.5, 9.0] {
        let two = [210.0 - off, 210.0 + off];
        d.dashed.extend(two.map(|y| [440.0, y, 470.0, y]));
    }
    d.sizes.push(across(60.0, X, 280.0, 120.0));
    let mut file = d.file();
    let round = |x: f64| [[x + 7.5, 210.0], [x, 217.5], [x - 7.5, 210.0]];
    common::size(&mut file, "diameter", 5.0, &round(280.0), Some("THRU"));
    common::size(&mut file, "diameter", 5.0, &round(160.0), None);
    asked(&file, "dashed lines that no round and no outline explains");
}

#[test]
fn a_hole_from_behind_can_have_drawn_the_rest_of_the_walls() {
    // 5 mm deep from the front, and beside it another one 5 mm deep from behind: together their walls go from face to face.
    let mut file = plate(&[201.0, 219.0]).file();
    draw(
        &mut file,
        0.7,
        "dash",
        &[],
        &[[280.0, 210.0, 9.0, 0.0, TAU]],
    );
    asked(
        &file,
        "a hidden circle can have drawn its lines in the view from the right",
    );
}
