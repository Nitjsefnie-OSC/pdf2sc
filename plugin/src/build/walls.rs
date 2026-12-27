//! Whether a hole goes through when no word beside it says so (#128): another view shows its two walls, hidden or cut, all the
//! way from face to face. What another hole at the same height may have drawn says nothing.
//! Provenance: original code; plane geometry.

use super::outer::Loop;
use super::page::{Line, near};
use super::places::{Round, Solver};
use super::sides::{page_at, runs, toward};
use super::windows::{covered, crossings};
use super::{Res, stop};

/// Points: two places that are one.
const NEAR: f64 = 0.6;

/// The rule for a hole that nobody can know the depth of.
pub const NO_DEPTH_AT_ALL: &str = "a circle that is neither THRU nor has a depth";

/// Whether these lines run along both walls of a hole, at `middle` along the paper's k, wherever there is the part. `walls`: the
/// least and the greatest distance of a wall from the middle.
fn both_walls(lines: &[Line], of: &Loop, k: usize, middle: f64, walls: [f64; 2]) -> bool {
    let along = |sign: f64| {
        let level = lines.iter().filter(|l| near(l.0[k], l.1[k], 0.05));
        level
            .map(|l| l.0[k])
            .filter(|at| {
                let off = (at - middle) * sign;
                walls[0] - NEAR < off && off < walls[1] + NEAR
            })
            .any(|at| {
                let ends = crossings(of, k, at);
                let whole = !ends.is_empty() && ends.len().is_multiple_of(2);
                whole && ends.chunks(2).all(|e| covered(lines, k, at, e[0], e[1]))
            })
    };
    along(1.0) && along(-1.0)
}

/// The view that shows the hole of this round going through, in words. `hatched`: the view that is a section.
pub fn goes_on(
    solver: &Solver,
    loops: &[Loop],
    hatched: Option<usize>,
    view: usize,
    round: &Round,
) -> Option<&'static str> {
    let role = solver.views[view].role;
    let deep = toward(role).0;
    let r = round.arc.radius;
    let given = &solver.sizes[round.given];
    // A thread is drawn at its core, its drill or its outside.
    let walls = given.tap.as_ref().map_or([r, r], |t| {
        let by = r / given.value;
        [r.min(t.core * by), 1.1 * r.max(t.major * by)]
    });
    for (i, w) in solver.views.iter().enumerate().filter(|(i, _)| *i != view) {
        let Some(k) = (0..2).find(|k| runs(w.role)[1 - k].0 == deep) else {
            continue;
        };
        let axis = runs(w.role)[k].0;
        let Some(j) = (0..2).find(|j| runs(role)[*j].0 == axis) else {
            continue;
        };
        let along = solver.on(view, j, round.arc.centre[j]).1;
        // Another hole that has a wall at the same height, seen from there, may be the one that is drawn.
        let hides = |(n, o): &(usize, Round)| {
            let other = solver.views[*n].role;
            let here = (0..2).find(|j| runs(other)[*j].0 == axis);
            let off = here.map(|j| (solver.on(*n, j, o.arc.centre[j]).1 - along).abs());
            o.given != round.given
                && toward(other).0 == deep
                && off.is_some_and(|off| near(off, 0.0, NEAR) && near(o.arc.radius, r, 1.5))
        };
        if solver.radii.iter().any(hides) {
            continue;
        }
        let mut lines = w.dashed.clone();
        if hatched == Some(i) {
            lines.extend(&w.lines);
        }
        if both_walls(&lines, &loops[i], k, page_at(w, k, along), walls) {
            return Some(w.called());
        }
    }
    None
}

/// What was assumed about a hole that nobody says to go through, or the question how deep it is.
pub fn through(
    solver: &Solver,
    loops: &[Loop],
    hatched: Option<usize>,
    view: usize,
    round: &Round,
) -> Res<String> {
    let name = solver.sizes[round.given].name();
    match goes_on(solver, loops, hatched, view, round) {
        Some(by) => Ok(format!(
            "the hole {name} goes through: the drawing does not say it, and {by} shows its walls from face to face"
        )),
        None => Err(stop(NO_DEPTH_AT_ALL, &name)),
    }
}
