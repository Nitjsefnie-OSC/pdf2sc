//! A diameter that is measured beside its circle (#201): its marks stand at the arrows, on no circle. Two extension lines lead
//! from them to the sides of the circle; or it stands at the walls of the hole in a section or between dashed lines, and the
//! view beside it shows the circle, as wide and in line with them. The size gets its place there.
//! Provenance: original code; plane geometry.

use super::Given;
use super::page::{Arc, Group, P, View, circle, near};
use super::unplaced::{marks, own};
use crate::file::Kind;

/// Points: two places that are one.
const SLIP: f64 = 0.3;
/// Points: an extension line ends so near to the side of its circle, and goes on so far behind the arrows.
const GAP: f64 = 7.0;
const BEHIND: f64 = 14.0;

/// Do two lines of the view run beside each other, so far from this middle across the paper's k?
fn walls(v: &View, k: usize, middle: f64, half: f64) -> bool {
    let lines = || v.lines.iter().chain(&v.dashed);
    let at = |place: f64| {
        lines().any(|(a, b)| {
            let along = (a[1 - k] - b[1 - k]).abs();
            near(a[k], place, SLIP) && near(b[k], place, SLIP) && along > 1.0
        })
    };
    at(middle - half) && at(middle + half)
}

/// Do two extension lines lead from the marks to both sides of this circle?
fn led(groups: &[Group], k: usize, (c, r): (P, f64), round: &Arc) -> bool {
    let (mark, side) = (c[1 - k], round.centre[1 - k]);
    let lines = || groups.iter().filter(|g| !g.dash).flat_map(|g| &g.lines);
    let at = |place: f64| {
        lines().any(|(a, b)| {
            let from = |p: &P, q: &P| near(p[1 - k], mark, BEHIND) && near(q[1 - k], side, GAP);
            near(a[k], place, SLIP) && near(b[k], place, SLIP) && (from(a, b) || from(b, a))
        })
    };
    at(c[k] - r) && at(c[k] + r)
}

/// The circle that a size with these marks measures.
fn seen(views: &[View], groups: &[Group], on_page: (P, f64)) -> Option<Arc> {
    let (c, r) = on_page;
    (0..2).find_map(|k| {
        let fits = |i: usize, a: &Arc| {
            let beside = |n: usize| n != i && walls(&views[n], k, c[k], r);
            a.whole()
                && near(a.radius, r, SLIP)
                && near(a.centre[k], c[k], SLIP)
                && (led(groups, k, on_page, a) || (0..views.len()).any(beside))
        };
        let all = views.iter().enumerate();
        all.flat_map(|(i, v)| v.arcs.iter().map(move |a| (i, a)))
            .find(|(i, a)| fits(*i, a))
            .map(|(_, a)| *a)
    })
}

/// Gives such diameters the marks of their circle. When several equal ones fit, one is as good as the other here: whether all
/// have the size is asked later, as for every size at one of several equal rounds.
pub fn across(views: &[View], groups: &[Group], sizes: &mut [Given]) {
    for s in sizes.iter_mut().filter(|s| s.kind == Kind::Diameter) {
        if views.iter().any(|v| own(v, s).is_some()) {
            continue;
        }
        let round = circle(&s.points).and_then(|on_page| seen(views, groups, on_page));
        if let Some(round) = round {
            s.points = marks(round.centre, round.radius);
        }
    }
}
