//! How deep a hole is when no word beside its diameter says it and the section shows its floor (#74): the two walls come down
//! from the face as far as a line that goes from wall to wall, and the sizes say where that line lies. A drawing of a
//! counterbore often has its depth only there, at a dimension line of its own.
//! Provenance: original code; plane geometry.

use super::num::Num;
use super::outer::Loop;
use super::page::{Line, near};
use super::places::{Round, Solver};
use super::sides::{page_at, runs, toward};
use super::windows::{covered, crossings};

/// Points: a wall and the side of its circle; two places that are one.
const NEAR: f64 = 0.3;
/// Points: a floor is so far from both faces.
const INSIDE: f64 = 1.0;

/// The places of the straight lines across the paper's k, each once.
fn places(lines: &[Line], k: usize) -> Vec<f64> {
    let level = lines.iter().filter(|l| near(l.0[k], l.1[k], 0.05));
    let mut out: Vec<f64> = level.map(|l| l.0[k]).collect();
    out.sort_by(f64::total_cmp);
    out.dedup_by(|a, b| near(*a, *b, 0.05));
    out
}

/// The depth of the hole with this round in a view, from the view that is a section. None when the section does not cut it,
/// when the floor can be the one of another hole, or when no size leads to it.
pub fn depth_in(
    solver: &Solver,
    loops: &[Loop],
    section: usize,
    view: usize,
    round: &Round,
) -> Option<Num> {
    let (v, w) = (&solver.views[view], &solver.views[section]);
    let (deep, sign) = toward(v.role);
    let down = (0..2).find(|k| runs(w.role)[*k].0 == deep)?;
    let across = 1 - down;
    let axis = runs(w.role)[across].0;
    let j = (0..2).find(|j| runs(v.role)[*j].0 == axis)?;
    let along = solver.on(view, j, round.arc.centre[j]).1;
    let middle = page_at(w, across, along);
    // The face where the hole begins, and the one behind it.
    let faces = crossings(&loops[section], across, middle);
    let &[a, b] = faces.as_slice() else {
        return None;
    };
    let up = |at: f64| sign * solver.on(section, down, at).1;
    let top = if up(a) > up(b) { a } else { b };
    let walls = places(&w.lines, across);
    let floor = |level: &f64| -> Option<f64> {
        let (low, high) = (top.min(*level), top.max(*level));
        let wall = |at: f64| covered(&w.lines, across, at, low, high);
        let halves = walls.iter().map(|x| middle - x).filter(|half| {
            *half > INSIDE
                && *half < round.arc.radius + NEAR
                && wall(middle - half)
                && wall(middle + half)
                && covered(&w.lines, down, *level, middle - half, middle + half)
        });
        halves.max_by(f64::total_cmp)
    };
    let inside = |y: &f64| a.min(b) + INSIDE < *y && *y < a.max(b) - INSIDE;
    let mut found: Vec<(f64, f64)> = Vec::new();
    for level in places(&w.lines, down).into_iter().filter(inside) {
        found.extend(floor(&level).map(|half| (level, half)));
    }
    let &[(level, half)] = found.as_slice() else {
        return None;
    };
    // Another round that is as wide and as far along can be the one that is cut there.
    let other = |(i, r): &(usize, Round)| {
        let role = solver.views[*i].role;
        let way = (0..2).find(|j| runs(role)[*j].0 == axis);
        let there = way.map(|j| solver.on(*i, j, r.arc.centre[j]).1);
        r.given != round.given
            && toward(role).0 == deep
            && r.arc.whole()
            && r.arc.radius > half - NEAR
            && there.is_some_and(|t| near(t, along, 1.0))
    };
    if solver.radii.iter().any(other) {
        return None;
    }
    let place = |at: f64| solver.place(section, down, at).ok().map(|p| p.1);
    let depth = place(top)?.sub(&place(level)?).times(sign);
    (depth.value > super::places::AGREE).then_some(depth)
}

/// The same for all equal rounds of a view: one of them is cut, and the size of all says that they are equal.
pub fn depth_of(
    solver: &Solver,
    loops: &[Loop],
    section: usize,
    view: usize,
    given: usize,
) -> Option<Num> {
    let equal = solver
        .radii
        .iter()
        .filter(|(i, r)| *i == view && r.given == given);
    let mut all = equal.filter_map(|(_, r)| depth_in(solver, loops, section, view, r));
    let first = all.next()?;
    all.all(|d| d == first).then_some(first)
}
