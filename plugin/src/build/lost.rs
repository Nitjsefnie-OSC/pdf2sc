//! Edges that are drawn and that the part would not have (#78): two corners so close on the paper that they get one place, or
//! an edge so short that it falls into one corner. The outline would come out fuller than it is drawn: that is a question.
//! Provenance: original code; plane geometry.

use super::outer::{Corner, split};
use super::page::{Line, P, TOUCH, View, dist, near};
use super::places::Solver;
use super::{Res, Stop, stop};

pub const TOO_SMALL: &str = "an edge that is drawn too small to be built";
/// Points: 0.05 mm on the paper, much less than a line is wide. What differs by less is one place in a file that rounds.
pub const SEEN: f64 = 0.15;

fn lost(view: &View, at: P) -> Stop {
    let [x, y] = [at[0] - view.x0, at[1] - view.y0].map(|far| super::measured(far.max(0.0)));
    let about = format!(
        "{}, {x} from its left end and {y} from its upper end",
        view.called()
    );
    stop(TOO_SMALL, &about)
}

/// Whether two places of an edge or of an outline can be told apart on the paper.
pub fn apart(a: f64, b: f64) -> bool {
    !near(a, b, SEEN)
}

/// No line and no round of a view falls into one corner of it.
pub fn no_short_edge(view: &View) -> Res<()> {
    let open = view.arcs.iter().filter(|c| !c.whole());
    let long = |c: &super::page::Arc| c.radius * c.sweep;
    let lines = view.lines.iter().map(|l| (l.0, l.1, dist(l.0, l.1)));
    let rounds = open.map(|c| (c.ends()[0], c.ends()[1], long(c)));
    let mut short = lines
        .chain(rounds)
        .filter(|(a, b, long)| *long >= SEEN && dist(*a, *b) < 2.0 * TOUCH)
        .peekable();
    if short.peek().is_none() {
        return Ok(());
    }
    let pieces = split(view);
    match short.find(|(a, b, _)| pieces.near(*a) == pieces.near(*b)) {
        Some((a, ..)) => Err(lost(view, a)),
        None => Ok(()),
    }
}

/// Corners of an outline that are apart on the paper do not share the place of one size.
pub fn no_shared_place(solver: &Solver, view: usize, corners: &[Corner]) -> Res<()> {
    // The same mark of the solver gives both.
    let one = |axis: usize, places: [f64; 2]| {
        let known = places.map(|at| solver.known(axis, at));
        matches!(known, [Some(a), Some(b)] if std::ptr::eq(a, b))
    };
    for k in 0..2 {
        for (i, a) in corners.iter().enumerate() {
            let shares = |b: &&Corner| {
                let [(axis, p), (_, q)] = [a, *b].map(|c| solver.on(view, k, c.at[k]));
                apart(p, q) && one(axis, [p, q])
            };
            if corners[i + 1..].iter().any(|b| shares(&b)) {
                return Err(lost(&solver.views[view], a.at));
            }
        }
    }
    Ok(())
}

/// The places along a turned part where something begins or ends, from left to right. Two edges that are apart are two places.
pub fn stops(view: &View, dashed: &[Line]) -> Res<Vec<f64>> {
    let mut out: Vec<f64> = Vec::new();
    let ends = |lines: &[Line]| -> Vec<P> { lines.iter().flat_map(|l| [l.0, l.1]).collect() };
    for p in ends(&view.lines) {
        match out.iter().find(|s| near(**s, p[0], TOUCH)) {
            Some(s) if apart(*s, p[0]) => return Err(lost(view, p)),
            Some(_) => {}
            None => out.push(p[0]),
        }
    }
    // A dashed line can end in a gap, a little before the edge that it goes to.
    for p in ends(dashed) {
        if !out.iter().any(|s| near(*s, p[0], TOUCH)) {
            out.push(p[0]);
        }
    }
    out.sort_by(f64::total_cmp);
    Ok(out)
}

/// A slanted edge of a turned part whose two ends go by one diameter would be a level one.
pub fn no_flat_cone(view: &View, a: P, b: P) -> Res<()> {
    if apart(a[1], b[1]) {
        return Err(lost(view, a));
    }
    Ok(())
}
