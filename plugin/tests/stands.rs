//! The part stands in the design as the front view shows it (#153): X to the right, Z up, the eye on the side of -Y.
//! Original code.

mod common;

use common::open;
use pdf2sc_plugin::build::page::Role;
use pdf2sc_plugin::build::sides::{runs, toward, upward};
use pdf2sc_plugin::part::Part;
use serde_json::Value;

const ALL: [Role; 5] = [
    Role::Front,
    Role::Above,
    Role::Right,
    Role::Left,
    Role::Below,
];

fn along((axis, sign): (usize, f64)) -> [f64; 3] {
    let mut out = [0.0; 3];
    out[axis] = sign;
    out
}

/// The way to the right on the paper, the way up on it, and the way to the eye.
fn ways(role: Role) -> [[f64; 3]; 3] {
    let on = |k: usize| along((runs(role)[k].0, upward(role, k)));
    [on(0), on(1), along(toward(role))]
}

#[test]
fn up_on_the_front_view_is_up_in_the_design() {
    let (x, y, z) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    let not = |v: [f64; 3]| v.map(|n| 0.0 - n);
    assert_eq!(ways(Role::Front), [x, z, not(y)]);
    assert_eq!(ways(Role::Above), [x, y, z]);
    assert_eq!(ways(Role::Right), [y, z, x]);
    assert_eq!(ways(Role::Left), [not(y), z, not(x)]);
    assert_eq!(ways(Role::Below), [x, not(y), not(z)]);
}

/// Right, up and towards the eye are a right hand in each view: else the part would be its mirror image.
#[test]
fn no_view_is_mirrored() {
    for role in ALL {
        let [r, u, eye] = ways(role);
        let cross = [
            r[1] * u[2] - r[2] * u[1],
            r[2] * u[0] - r[0] * u[2],
            r[0] * u[1] - r[1] * u[0],
        ];
        assert_eq!(cross, eye);
    }
}

/// The outline of the plate is drawn in the plane of the front view.
#[test]
fn the_outline_of_the_front_view_stands() {
    let text = include_str!("../../format/examples/plate-with-lines.pdf2sc.json");
    let file: Value = serde_json::from_str(text).unwrap();
    let (kept, _) = open(&file, &[]);
    let Part::Can(plan) = &kept.part else {
        panic!("a plan")
    };
    assert_eq!(plan.steps[0].0, "sketch.create");
    assert_eq!(plan.steps[0].1["plane"], "XZ");
}
