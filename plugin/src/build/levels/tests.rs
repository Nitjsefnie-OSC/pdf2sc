//! Tests of the net and of the search, on views that are drawn here from boxes.

use super::super::page::{Line, Role, View};
use super::fit::fits;
use super::grid::Net;
use super::shape::{UNDERCUT, What, shape};
use super::slant::slanted;
use super::squares::SLANTED;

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

/// A step of 16 x 16 along one edge of 80 x 60 x 30, or that edge cut slanted: from the front and from above both show these lines.
#[test]
fn a_step_along_each_edge_that_no_view_looks_along_can_be_slanted() {
    let across = |y: f64| [[0.0, y, 80.0, y]];
    for up in [true, false] {
        for back in [true, false] {
            let front = across(if up { 116.0 } else { 114.0 });
            let above = across(if back { 16.0 } else { 44.0 });
            // The front view sees the front edges, and the view from above the upper ones.
            let front: [&[[f64; 4]]; 2] = if back { [&[], &front] } else { [&front, &[]] };
            let (seen, hidden): (&[_], &[_]) = if up { (&above, &[]) } else { (&[], &above) };
            let whole = [frame(0.0, 0.0, 80.0, 60.0), seen.to_vec()].concat();
            let views = [
                view(
                    Role::Front,
                    &[frame(0.0, 100.0, 80.0, 130.0), front[0].to_vec()].concat(),
                    front[1],
                ),
                view(Role::Above, &whole, hidden),
            ];
            let net = Net::new(&views).expect("a net");
            let all = fits(&net).expect("a part");
            assert!(!slanted(&net, &all[0]).is_empty(), "up {up}, back {back}");
        }
    }
}

#[test]
fn a_slanted_edge_behind_a_notch_is_one_in_all_its_pieces() {
    // A notch in the front face divides the net in three. No piece of the upper back edge can be slanted alone: there would be a line
    // where it ends.
    let front = [
        frame(0.0, 100.0, 80.0, 130.0),
        vec![[30.0, 100.0, 30.0, 130.0], [50.0, 100.0, 50.0, 130.0]],
    ]
    .concat();
    let above = [
        [0.0, 0.0, 80.0, 0.0],
        [0.0, 0.0, 0.0, 60.0],
        [80.0, 0.0, 80.0, 60.0],
        [0.0, 60.0, 30.0, 60.0],
        [30.0, 60.0, 30.0, 50.0],
        [30.0, 50.0, 50.0, 50.0],
        [50.0, 50.0, 50.0, 60.0],
        [50.0, 60.0, 80.0, 60.0],
        [0.0, 16.0, 80.0, 16.0],
    ];
    let views = [
        view(Role::Front, &front, &[[0.0, 116.0, 80.0, 116.0]]),
        view(Role::Above, &above, &[]),
    ];
    let net = Net::new(&views).expect("a net");
    let all = fits(&net).expect("a part");
    assert!(all.iter().all(|full| !slanted(&net, full).is_empty()));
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

/// A box of 80 x 60 x 30 from which this is cut or left, as the front view and the one from above show it: the lines inside of both.
fn block(front: &[[f64; 4]], dashed: &[[f64; 4]], above: &[[f64; 4]]) -> Net {
    let front = [frame(0.0, 100.0, 80.0, 130.0), front.to_vec()].concat();
    let above = [frame(0.0, 0.0, 80.0, 60.0), above.to_vec()].concat();
    let views = [
        view(Role::Front, &front, dashed),
        view(Role::Above, &above, &[]),
    ];
    Net::new(&views).expect("a net")
}

#[test]
fn a_pocket_is_cut_from_the_area_around_it() {
    // 20 deep, from 10 to 70 and from 15 to 45.
    let dashed = [
        [10.0, 100.0, 10.0, 120.0],
        [70.0, 100.0, 70.0, 120.0],
        [10.0, 120.0, 70.0, 120.0],
    ];
    let net = block(&[], &dashed, &frame(10.0, 15.0, 70.0, 45.0));
    let all = fits(&net).expect("a part");
    assert_eq!(all.len(), 1);
    let its = shape(&net, &all[0], 1).expect("a shape");
    let what: Vec<What> = its.acts.iter().map(|a| a.what).collect();
    assert_eq!(what, [What::Body { to: 2 }, What::Lower { from: 2, to: 1 }]);
    // Nine cells, and only the one in the middle is cut.
    let cut: Vec<usize> = (0..9).filter(|i| its.acts[1].cells[*i]).collect();
    assert_eq!(cut, [4]);
}

#[test]
fn a_hollow_below_a_narrower_one_is_left_out() {
    let net = block(
        &[],
        &[
            [20.0, 100.0, 20.0, 110.0],
            [60.0, 100.0, 60.0, 110.0],
            [10.0, 110.0, 20.0, 110.0],
            [60.0, 110.0, 70.0, 110.0],
            [10.0, 110.0, 10.0, 120.0],
            [70.0, 110.0, 70.0, 120.0],
            [10.0, 120.0, 70.0, 120.0],
        ],
        &frame(20.0, 20.0, 60.0, 40.0),
    );
    let all = fits(&net).expect("a part");
    let refused = |full| shape(&net, full, 1).err().map(|why| why.rule);
    let all: Vec<Option<String>> = all.iter().map(refused).collect();
    assert!(
        all.iter().all(|why| why.as_deref() == Some(UNDERCUT)),
        "{all:?}"
    );
}

#[test]
fn a_dashed_slanted_line_is_left_out() {
    let front = frame(0.0, 100.0, 80.0, 130.0);
    let views = [
        view(Role::Front, &front, &[[10.0, 110.0, 30.0, 125.0]]),
        view(Role::Above, &frame(0.0, 0.0, 80.0, 60.0), &[]),
    ];
    let why = Net::new(&views).err().map(|why| why.rule);
    assert_eq!(why.as_deref(), Some(SLANTED));
}
