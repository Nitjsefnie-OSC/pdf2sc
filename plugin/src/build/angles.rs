//! An angle on a part that is built from lengths and rounds alone. No place goes by it: when the other sizes give both of its
//! sides, it says once more what they say, and that is checked (#148). Else it is a question, as it may be the only size that
//! says it.
//! Provenance: original code; plane geometry. The page only says which edges are meant, and never how they lie.

use super::given::{ANGLE, Sizes};
use super::num::sizes_in;
use super::page::{Line, P, View, dist, near};
use super::places::{AGREE, NO_SIZE, Solver};
use super::sides::runs;
use super::{Given, Res, Stop, stop};
use crate::measure::tidy;

/// Points: how far a mark of an angle may be beside its edge, or the line on which that goes on.
const BESIDE: f64 = 0.5;
/// Points: a line that is no longer shows no direction.
const SHORT: f64 = 1.0;

/// The edge or middle line that runs along from the corner to this mark, and how far beyond its ends the mark is: of those in
/// one line the nearest.
fn side(v: &View, corner: P, mark: P) -> Option<(f64, Line)> {
    let all = v.lines.iter().chain(&v.dashed).chain(&v.middles);
    let beyond = |&(a, b): &Line| {
        let long = dist(a, b);
        let way = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
        let off = |p: P| ((p[0] - a[0]) * way[1] - (p[1] - a[1]) * way[0]).abs();
        let along = (mark[0] - a[0]) * way[0] + (mark[1] - a[1]) * way[1];
        let is = long > SHORT && off(corner) < BESIDE && off(mark) < BESIDE;
        is.then(|| ((-along).max(along - long).max(0.0), (a, b)))
    };
    all.filter_map(beyond).min_by(|a, b| a.0.total_cmp(&b.0))
}

/// How a line of a view lies by the sizes, in degrees on the paper from the corner to the mark, and how far their rounding can
/// turn it. None when they do not lead to its ends.
fn turned(solver: &Solver, view: usize, (a, b): Line, to: P, rounding: f64) -> Option<(f64, f64)> {
    let page = [b[0] - a[0], b[1] - a[1]];
    let mut way = page;
    let mut off = 0.0;
    // What is drawn level or upright is so on the part.
    if !page.iter().any(|d| near(*d, 0.0, 0.05)) {
        let mut sizes = 0;
        for k in 0..2 {
            let (_, from) = solver.place(view, k, a[k]).ok()?;
            let by = solver.place(view, k, b[k]).ok()?.1.sub(&from);
            sizes += sizes_in(&by.text()).count();
            way[k] = by.value * runs(solver.views[view].role)[k].1;
        }
        off = (sizes as f64 * rounding / way[0].hypot(way[1])).to_degrees();
    }
    let back = page[0] * to[0] + page[1] * to[1] < 0.0;
    let turn = way[1].atan2(way[0]).to_degrees();
    Some((turn + if back { 180.0 } else { 0.0 }, off))
}

/// How large this angle is by the other sizes, and how far their rounding can move that.
fn measured(solver: &Solver, s: &Given, rounding: f64) -> Option<(f64, f64)> {
    let &[corner, p, q] = s.points.as_slice() else {
        return None;
    };
    let sides = |view: usize| {
        let [one, other] = [p, q].map(|mark| side(&solver.views[view], corner, mark));
        let (one, other) = (one?, other?);
        (one.1 != other.1).then_some((one.0 + other.0, view, [one.1, other.1]))
    };
    let all = (0..solver.views.len()).filter_map(sides);
    let (_, view, [one, other]) = all.min_by(|a, b| a.0.total_cmp(&b.0))?;
    let lies = |line: Line, mark: P| {
        let to = [mark[0] - corner[0], mark[1] - corner[1]];
        turned(solver, view, line, to, rounding)
    };
    let (one, other) = (lies(one, p)?, lies(other, q)?);
    let turn = (other.0 - one.0).rem_euclid(360.0);
    // The file does not say from which side to which the angle goes: its number does.
    let back = 360.0 - turn;
    let is = if (back - s.value).abs() < (turn - s.value).abs() {
        back
    } else {
        turn
    };
    Some((is, one.1 + other.1))
}

/// Every angle has to be true in the part. Comes back with what is not checked.
pub fn agree(solver: &Solver, all: &Sizes) -> Res<Vec<String>> {
    let [length, angle] = all.rounding;
    let mut out = Vec::new();
    for s in &all.angles {
        let Some((is, slack)) = measured(solver, s, length) else {
            return Err(stop(ANGLE, &s.name()));
        };
        let off = (is - s.value).abs();
        if off > angle + slack + AGREE {
            let by = tidy(off, 3);
            let about = format!("{} is {by} degrees off from what the others say", s.name());
            return Err(stop("sizes that do not add up", &about));
        }
        if s.count > 1 {
            out.push(format!(
                "that {} is there {} times: only the one at its marks is compared with the other sizes",
                s.name(),
                s.count
            ));
        }
    }
    Ok(out)
}

/// A place without a size, with the angles: the person may think that one of them gives it.
pub fn beside(why: Stop, angles: &[Given]) -> Stop {
    if why.rule != NO_SIZE || angles.is_empty() {
        return why;
    }
    let names: Vec<String> = angles.iter().map(Given::name).collect();
    let about = format!(
        "{}; no place goes by an angle ({})",
        why.about,
        names.join(", ")
    );
    Stop { about, ..why }
}
