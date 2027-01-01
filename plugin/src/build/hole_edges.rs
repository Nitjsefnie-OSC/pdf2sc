//! A length that goes to the edge of a hole and not to its middle (#572): its extension line stands at the outermost point of the round.
//! The middle is half the diameter farther, as a formula. Where the line stands says which of the two is meant. Where something else
//! stands there too, nothing is taken, and the place is asked or measured as before. A hole so small that both are one place on paper
//! has a mark with both values.
//! Provenance: original code; plane geometry.

use super::Given;
use super::num::Num;
use super::over_round::{other_there, outermost};
use super::page::{Arc, P, View, near};
use super::places::{Round, Solver};
use crate::file::Kind;
use crate::measure::tidy;

/// Behind what was taken at a hole whose edge and middle are one place on paper, for the mark at the size.
pub const SMALL: &str = ": its edge and its middle are one place on the drawing";
/// Between the size and what was taken.
pub const TAKEN: &str = " is taken to the ";

/// Points: so near to the edge the extension line stands.
const AT: f64 = 0.4;
/// Points: by so much the line has to stand nearer to the one than to the other, else both fit.
const SURE: f64 = 0.25;
/// Points: two places that the file draws as one.
const ONE: f64 = 0.05;

/// What an end of a length is about.
pub struct Meant {
    /// The number of the round among those that were asked about.
    pub round: usize,
    /// From the edge to the middle along the paper, in radii: 1 or -1, and 0 when the length goes to the middle.
    pub way: f64,
    /// Edge and middle both fit.
    pub both: bool,
}

/// The hole whose edge stands where a length ends, along the paper's k. None when the length is about its middle, or can be about
/// something else. `rounds`: those of this view with a size.
pub fn meant(v: &View, rounds: &[&Arc], k: usize, value: f64) -> Option<Meant> {
    let whole = rounds.iter().enumerate().filter(|(_, c)| c.whole());
    // Another width of line can be only a mark (docs/decisions/201-drawn-holes.md).
    let whole = whole.filter(|(_, c)| c.other.is_none());
    let edges = whole.flat_map(|(i, c)| outermost(c, k).map(move |at| (i, *c, at)));
    let off = |at: f64| (at - value).abs();
    let (round, c, edge) = edges
        .filter(|e| off(e.2) <= AT)
        .min_by(|a, b| off(a.2).total_cmp(&off(b.2)))?;
    let middle = c.centre[k];
    if off(middle) + SURE <= off(edge) {
        return None;
    }
    // Equal holes in line have their edges there together.
    let like = |a: &&Arc| near(a.centre[k], middle, ONE) && near(a.radius, c.radius, ONE);
    let its: Vec<&Arc> = v.arcs.iter().filter(like).collect();
    if other_there(v, k, value, &its, Some(middle)) {
        return None;
    }
    let at_edge = off(edge) + SURE <= off(middle);
    Some(Meant {
        round,
        way: if at_edge {
            (middle - edge).signum()
        } else {
            0.0
        },
        both: !at_edge || c.radius < 2.0 * AT,
    })
}

/// What was taken at a small hole. `to_middle`: how long it is to the middle; `to_edge`: the same when the other one is meant.
fn told(s: &Given, at_edge: bool, [taken, other]: [f64; 2]) -> String {
    let what = ["middle", "edge"][usize::from(at_edge)];
    let [taken, other] = [taken, other].map(|mm| tidy(mm.abs(), 4));
    let name = s.name();
    format!(
        "{name}{TAKEN}{what} of a small hole: to its middle it is {taken} mm, and {other} mm when that is not meant{SMALL}"
    )
}

/// What to say when edge and middle both fit. `long`: from the other end to the middle, as it was taken. `sign`: 1 when the middle lies
/// farther away than the edge.
fn doubt(s: &Given, meant: &Meant, radius: f64, sign: f64) -> Option<String> {
    let at_edge = meant.way != 0.0;
    let by = if at_edge { sign * radius } else { 0.0 };
    // To the middle, the length is the number itself; to the edge, one radius more or less.
    let other = if at_edge {
        s.value
    } else {
        s.value + sign * radius
    };
    meant.both.then(|| told(s, at_edge, [s.value + by, other]))
}

/// Whether the middle of this round lies farther from the other end than its edge there.
fn beyond(middle: f64, here: f64, other_end: f64) -> f64 {
    if (middle - other_end).abs() >= (here - other_end).abs() {
        1.0
    } else {
        -1.0
    }
}

/// A length along the paper: which way.
fn along(s: &Given) -> Option<(usize, [P; 2])> {
    let (Kind::Length, &[p, q]) = (s.kind, s.points.as_slice()) else {
        return None;
    };
    let k = (0..2).find(|k| near(p[1 - k], q[1 - k], 0.3))?;
    Some((k, [p, q]))
}

/// Both ends of a length with what they are about, when one of them is at a hole. Not when it goes across one hole: that is a question
/// about its size (over_round.rs).
fn ends(v: &View, arcs: &[&Arc], k: usize, ends: [P; 2]) -> [Option<Meant>; 2] {
    let both = ends.map(|e| meant(v, arcs, k, e[k]));
    match &both {
        [Some(a), Some(b)] if a.round == b.round => [None, None],
        _ => both,
    }
}

impl Solver<'_> {
    /// Leads the lengths that end at the edge of a hole on to its middle. `rounds`: those of each view that have a size.
    pub fn hole_edges(&mut self, rounds: &[Vec<Round>]) {
        for s in self.sizes {
            let Some((k, [p, q])) = along(s) else {
                continue;
            };
            // Its wall in the view beside stands at the same place: the nearest view that shows either has the size.
            let Some(view) = self.view_at(p, q, k, true) else {
                continue;
            };
            // The wall of a tapped hole is not drawn where its drill is.
            let sizes = self.sizes;
            let plain = |r: &&Round| sizes[r.given].tap.is_none() && r.given != s.size;
            let rounds: Vec<&Round> = rounds[view].iter().filter(plain).collect();
            let arcs: Vec<&Arc> = rounds.iter().map(|r| &r.arc).collect();
            let found = ends(&self.views[view], &arcs, k, [p, q]);
            for (i, meant) in found.into_iter().enumerate() {
                let Some(meant) = meant else { continue };
                let round = rounds[meant.round];
                let (here, far) = ([p, q][i][k], [q, p][i][k]);
                let middle = round.arc.centre[k];
                let sign = beyond(middle, here, far);
                self.taken
                    .extend(doubt(s, &meant, round.radius.value, sign));
                if meant.way == 0.0 {
                    continue;
                }
                let (axis, at) = self.on(view, k, middle);
                let (_, edge) = self.on(view, k, middle - meant.way * round.arc.radius);
                let by = round.radius.times((at - edge).signum());
                self.lead_on(s.size, i == 1, axis, at, &by);
            }
        }
    }
}

/// The same on a flat plate, whose sizes end at corners and middles only: the places that the length is between, how long it is from one
/// to the other, and what to say about it. `radii`: of the holes, in the order of the arcs of the view.
pub fn on_a_plate(v: &View, radii: &[Option<Num>], s: &Given) -> (Vec<P>, Num, Vec<String>) {
    let (mut points, mut num, mut said) = (s.points.clone(), s.num(), Vec::new());
    let Some((k, both)) = along(s) else {
        return (points, num, said);
    };
    let arcs: Vec<&Arc> = v.arcs.iter().collect();
    for (i, meant) in ends(v, &arcs, k, both).into_iter().enumerate() {
        let Some(meant) = meant else { continue };
        let Some(radius) = &radii[meant.round] else {
            continue;
        };
        let middle = arcs[meant.round].centre[k];
        let sign = beyond(middle, both[i][k], both[1 - i][k]);
        said.extend(doubt(s, &meant, radius.value, sign));
        points[i][k] = middle;
        if meant.way != 0.0 {
            num = num.add(&radius.times(sign));
        }
    }
    (points, num, said)
}
