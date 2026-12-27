//! A view of a plate or a block that is a section: the walls and floors of the holes that it is cut through stand in it as
//! edges, and from them follows where it is cut.
//! Provenance: original code; plane geometry.

use super::explain::{Floor, floor_at, shown, way};
use super::outer::Loop;
use super::page::{Line, near};
use super::places::Solver;
use super::sheet::Section;
use super::sides::{runs, toward};
use super::{Res, stop};

/// A place on the page of another view: the view, the paper's way, and how far along it.
type Spot = (usize, usize, f64);

/// The middles, across the cut, of the holes whose wall is at this place of an axis.
fn walls(solver: &Solver, loops: &[Loop], view: usize, axis: usize, at: f64) -> Vec<Spot> {
    let look = toward(solver.views[view].role).0;
    let mut out = Vec::new();
    for (i, w) in solver.views.iter().enumerate().filter(|(i, _)| *i != view) {
        let ways = runs(w.role);
        let Some(j) = (0..2).find(|j| ways[*j].0 == axis && ways[1 - j].0 == look) else {
            continue;
        };
        let own = loops[i].arcs();
        for c in w.arcs.iter().filter(|c| c.whole() && !own.contains(&c.id)) {
            let sides = [c.centre[j] - c.radius, c.centre[j] + c.radius];
            if sides.iter().any(|s| near(solver.on(i, j, *s).1, at, 0.6)) {
                out.push((i, 1 - j, c.centre[1 - j]));
            }
        }
    }
    out
}

/// The lines of a hatched view that only a cut shows, and where it is cut. None when it shows no hole from inside.
pub fn cut(
    solver: &Solver,
    loops: &[Loop],
    view: usize,
    floors: &[Floor],
) -> Res<(Vec<Line>, Option<Section>)> {
    let v = &solver.views[view];
    let mut lines = Vec::new();
    let mut planes: Option<Vec<Spot>> = None;
    let along = |s: &Spot| solver.on(s.0, s.1, s.2).1;
    for line in &v.lines {
        let Some(k) = way(line.0, line.1).filter(|_| !shown(solver, loops, view, line)) else {
            continue;
        };
        let (axis, at) = solver.on(view, k, line.0[k]);
        let here = walls(solver, loops, view, axis, at);
        if !here.is_empty() {
            planes = Some(match planes {
                None => here,
                Some(old) => old
                    .into_iter()
                    .filter(|p| here.iter().any(|h| near(along(p), along(h), 0.5)))
                    .collect(),
            });
            lines.push(*line);
        } else if floors
            .iter()
            .any(|f| floor_at(solver, f, view, k).is_some_and(|place| near(place, at, 0.6)))
        {
            lines.push(*line);
        }
    }
    let Some(mut planes) = planes else {
        return Ok((lines, None));
    };
    planes.sort_by(|a, b| along(a).total_cmp(&along(b)));
    planes.dedup_by(|a, b| near(along(a), along(b), 0.5));
    let &[(i, j, middle)] = planes.as_slice() else {
        return Err(stop(
            "a section that does not show in one way where it is cut",
            v.called(),
        ));
    };
    let (axis, sign) = toward(v.role);
    let at = solver.place(i, j, middle)?.1.value;
    let section = Section {
        view,
        axis,
        sign,
        at,
    };
    Ok((lines, Some(section)))
}
