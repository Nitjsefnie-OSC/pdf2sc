//! Tests of the net and of the search, on views that are drawn here from boxes.

use super::super::page::{Line, Role, View};
use super::fit::fits;
use super::grid::Net;
use super::shape::{What, shape};
use super::slant::slanted;

fn view(role: Role, lines: &[[f64; 4]], dashed: &[[f64; 4]]) -> View {
    let line = |l: &[f64; 4]| -> Line { ([l[0], l[1]], [l[2], l[3]]) };
    let mut v = View::new(lines.iter().map(line).collect(), &[]);
    v.dashed = dashed.iter().map(line).collect();
    v.role = role;
    v
}

fn frame(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<[f64; 4]> {
    vec![
        [x0, y0, x1, y0],
        [x1, y0, x1, y1],
        [x0, y1, x1, y1],
        [x0, y0, x0, y1],
    ]
}

/// 80 x 50 x 32 with the right end down to 14, from the front and from above.
fn step() -> [View; 2] {
    let front = [
        [0.0, 100.0, 30.0, 100.0],
        [30.0, 100.0, 30.0, 118.0],
        [30.0, 118.0, 80.0, 118.0],
        [80.0, 118.0, 80.0, 132.0],
        [0.0, 132.0, 80.0, 132.0],
        [0.0, 100.0, 0.0, 132.0],
    ];
    let mut above = frame(0.0, 0.0, 80.0, 50.0);
    above.push([30.0, 0.0, 30.0, 50.0]);
    [
        view(Role::Front, &front, &[]),
        view(Role::Above, &above, &[]),
    ]
}

#[test]
fn a_step_is_one_part_with_two_heights() {
    let net = Net::new(&step()).expect("a net");
    assert_eq!(net.n, [2, 1, 2]);
    let all = fits(&net).expect("a part");
    assert_eq!(all.len(), 1);
    // Three of the four boxes: the one at the right above is empty.
    assert_eq!(all[0], [true, true, true, false]);
    let its = shape(&net, &all[0], 1).expect("a shape");
    let what: Vec<What> = its.acts.iter().map(|a| a.what).collect();
    assert_eq!(what, [What::Body { to: 2 }, What::Lower { from: 2, to: 1 }]);
    assert!(slanted(&net, &all[0]).is_empty());
}

#[test]
fn a_step_along_the_front_can_be_slanted() {
    // From the front one line across, from above one as well: a step, or a slanted face from the one line to the other.
    let mut front = frame(0.0, 100.0, 80.0, 130.0);
    front.push([0.0, 116.0, 80.0, 116.0]);
    let mut above = frame(0.0, 0.0, 80.0, 50.0);
    above.push([0.0, 34.0, 80.0, 34.0]);
    let views = [
        view(Role::Front, &front, &[]),
        view(Role::Above, &above, &[]),
    ];
    let net = Net::new(&views).expect("a net");
    let all = fits(&net).expect("a part");
    assert_eq!(all.len(), 1);
    assert!(!slanted(&net, &all[0]).is_empty());
}

#[test]
fn two_hidden_walls_are_two_parts() {
    // A high wall in front hides two low ones: 18 and 28 high, and nobody can say which is which.
    let front = frame(0.0, 100.0, 90.0, 140.0);
    let hidden = [
        [0.0, 130.0, 90.0, 130.0],
        [20.0, 122.0, 70.0, 122.0],
        [20.0, 112.0, 70.0, 112.0],
        [20.0, 112.0, 20.0, 130.0],
        [70.0, 112.0, 70.0, 130.0],
    ];
    let above = [
        frame(0.0, 0.0, 90.0, 60.0),
        vec![[0.0, 48.0, 90.0, 48.0]],
        frame(20.0, 26.0, 70.0, 40.0),
        frame(20.0, 4.0, 70.0, 18.0),
    ]
    .concat();
    let views = [
        view(Role::Front, &front, &hidden),
        view(Role::Above, &above, &[]),
    ];
    let net = Net::new(&views).expect("a net");
    let all = fits(&net).expect("parts");
    assert!(all.len() >= 2, "{}", all.len());
}
