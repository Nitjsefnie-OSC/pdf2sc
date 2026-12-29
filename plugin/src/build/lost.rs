//! Edges that are drawn and that the part would not have (#78): two corners so close on the paper that they get one place, or
//! an edge so short that it falls into one corner. The outline would come out fuller than it is drawn: that is a question.
//! Provenance: original code; plane geometry.

use super::outer::{Corner, split};
use super::page::{Line, P, TOUCH, View, dist, near};
use super::places::Solver;
use super::side_holes::SideHole;
use super::{Res, Stop, stop};

pub const TOO_SMALL: &str = "an edge that is drawn too small to be built";
/// Points: 0.05 mm on the paper, much less than a line is wide. What differs by less is one place in a file that rounds.
pub const SEEN: f64 = 0.15;

/// Two corners, or a hole and what is beside it, that would get one place.
pub const ONE_PLACE: &str = "two places that are drawn too close to tell apart";

fn lost(view: &View, at: P) -> Stop {
    at_place(TOO_SMALL, view, at)
}

fn at_place(rule: &'static str, view: &View, at: P) -> Stop {
    let [x, y] = [at[0] - view.x0, at[1] - view.y0].map(|far| super::measured(far.max(0.0)));
    let about = format!(
        "{}, {x} from its left end and {y} from its upper end",
        view.called()
    );
    stop(rule, &about)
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

/// Places of a view that are apart on the paper do not share the place of one size, nor with one of the `others`.
fn all_apart(solver: &Solver, (view, k): (usize, usize), places: &[P], others: &[P]) -> Res<()> {
    // The same mark of the solver gives both.
    let one = |axis: usize, places: [f64; 2]| {
        let known = places.map(|at| solver.known(axis, at));
        matches!(known, [Some(a), Some(b)] if std::ptr::eq(a, b))
    };
    for (i, a) in places.iter().enumerate() {
        let shares = |b: &P| {
            let [(axis, p), (_, q)] = [a, b].map(|c| solver.on(view, k, c[k]));
            apart(p, q) && one(axis, [p, q])
        };
        if places[i + 1..].iter().chain(others).any(shares) {
            return Err(at_place(ONE_PLACE, &solver.views[view], *a));
        }
    }
    Ok(())
}

/// The corners of an outline.
pub fn no_shared_place(solver: &Solver, view: usize, corners: &[Corner]) -> Res<()> {
    let places: Vec<P> = corners.iter().map(|c| c.at).collect();
    (0..2).try_for_each(|k| all_apart(solver, (view, k), &places, &[]))
}

/// The middles of the rounds that one view shows, and those of its holes also beside the ends of its lines. A hole can be seen
/// only from the side.
pub fn no_shared_middle(solver: &Solver, side: &[SideHole]) -> Res<()> {
    for (view, v) in solver.views.iter().enumerate() {
        let ends: Vec<P> = v.lines.iter().flat_map(|l| [l.0, l.1]).collect();
        let rounds = solver.radii.iter().filter(|r| r.0 == view);
        let (whole, open): (Vec<_>, Vec<_>) = rounds.map(|r| r.1.arc).partition(|c| c.whole());
        let [whole, open] =
            [whole, open].map(|all| all.iter().map(|c| c.centre).collect::<Vec<P>>());
        for k in 0..2 {
            let mut holes = whole.clone();
            let walls = side.iter().flat_map(|h| &h.sides);
            for w in walls.filter(|w| w.view == view && w.across_k == k) {
                let mut at = [w.edge; 2];
                at[k] = w.middle;
                holes.push(at);
            }
            all_apart(solver, (view, k), &holes, &[&open[..], &ends[..]].concat())?;
            all_apart(solver, (view, k), &open, &[])?;
        }
    }
    Ok(())
}

/// Whether this end of a line lies on another one that goes another way.
fn meets(p: P, own: &Line, all: &[&Line]) -> bool {
    let way = |l: &Line| {
        let long = dist(l.0, l.1).max(1e-9);
        [(l.1[0] - l.0[0]) / long, (l.1[1] - l.0[1]) / long]
    };
    let u = way(own);
    all.iter().any(|l| {
        let (v, from) = (way(l), [p[0] - l.0[0], p[1] - l.0[1]]);
        let t = (from[0] * v[0] + from[1] * v[1]).clamp(0.0, dist(l.0, l.1));
        let on = [l.0[0] + v[0] * t, l.0[1] + v[1] * t];
        (u[0] * v[1] - u[1] * v[0]).abs() > 0.1 && dist(p, on) < SEEN
    })
}

/// The places along a turned part where something begins or ends, from left to right. Two edges that are apart are two places.
pub fn stops(view: &View, dashed: &[Line]) -> Res<Vec<f64>> {
    let mut hidden = dashed.to_vec();
    if !dashed.is_empty() {
        // A small hidden round goes from place to place as a chamfer does.
        let chords = view.dashed_arcs.iter().map(|c| c.ends().into());
        hidden.extend(chords.filter(|l: &Line| dist(l.0, l.1) < TOUCH));
    }
    let all: Vec<&Line> = view.lines.iter().chain(&hidden).collect();
    // A dashed line can end in a gap, a little before the edge that it goes to. Where it meets an edge its end is a place, and
    // an upright one is at its place wherever it ends.
    let is_sure = |p: P, l: &Line| near(l.0[0], l.1[0], 0.05) || meets(p, l, &all);
    let ends = hidden.iter().flat_map(|l| [(l.0, l), (l.1, l)]);
    let (sure, loose): (Vec<_>, Vec<_>) = ends.partition(|(p, l)| is_sure(*p, l));
    let mut out: Vec<f64> = Vec::new();
    let seen = view.lines.iter().flat_map(|l| [l.0, l.1]);
    for p in seen.chain(sure.into_iter().map(|e| e.0)) {
        match out.iter().find(|s| near(**s, p[0], TOUCH)) {
            Some(s) if apart(*s, p[0]) => return Err(lost(view, p)),
            Some(_) => {}
            None => out.push(p[0]),
        }
    }
    for (p, _) in loose {
        if !out.iter().any(|s| near(*s, p[0], TOUCH)) {
            out.push(p[0]);
        }
    }
    out.sort_by(f64::total_cmp);
    Ok(out)
}

/// Two edges of a turned part that are not equally wide on the paper go by one diameter only when a mark says so. `drawn`: the
/// size of each edge, and half of how wide it is. `told`: the sizes with a mark, because an edge is drawn otherwise (scale.rs).
pub fn no_shared_width(view: &View, drawn: &[(usize, f64, bool)], told: &[usize]) -> Res<()> {
    let shares = |a: &&(usize, f64, bool)| {
        !told.contains(&a.0) && drawn.iter().any(|b| a.0 == b.0 && apart(a.1, b.1))
    };
    let Some(a) = drawn.iter().find(shares) else {
        return Ok(());
    };
    let y = (view.y0 + view.y1) / 2.0 - a.1;
    let lines = view.lines.iter().chain(&view.dashed);
    let at = lines.flat_map(|l| [l.0, l.1]).find(|p| near(p[1], y, 1e-6));
    Err(lost(view, at.unwrap_or([view.x0, y])))
}

/// A slanted edge of a turned part whose two ends go by one diameter would be a level one.
pub fn no_flat_cone(view: &View, a: P, b: P) -> Res<()> {
    if apart(a[1], b[1]) {
        return Err(lost(view, a));
    }
    Ok(())
}
