//! Dashed and middle lines that are only partly inside of a view (#78). The look afterwards compares those that lie inside; the
//! others would be left out in silence. The two axes of a sheet, which cross a whole view, are named and passed over (#201).
//! Provenance: original code; plane geometry.

use super::frame::place;
use super::page::{Group, Line, P, TOUCH, View, dist, near};
use super::sides::place_on;
use super::{Res, stop};

/// Points: a line that is less inside of a view only ends at it.
const INSIDE: f64 = 2.0;

/// How much of a line lies inside of a view.
pub fn inside((a, b): Line, v: &View) -> f64 {
    let (mut from, mut to) = (0.0_f64, 1.0_f64);
    for (k, low, high) in [(0, v.x0, v.x1), (1, v.y0, v.y1)] {
        let way = b[k] - a[k];
        if way.abs() < 1e-9 {
            if a[k] <= low || high <= a[k] {
                return 0.0;
            }
            continue;
        }
        let (s, t) = ((low - a[k]) / way, (high - a[k]) / way);
        (from, to) = (from.max(s.min(t)), to.min(s.max(t)));
    }
    (to - from).max(0.0) * dist(a, b)
}

/// Whether a middle line belongs to a round that a view shows, or to the middle of its own view.
fn has_round((a, b): Line, own: usize, views: &[View]) -> bool {
    let v = &views[own];
    let long = dist(a, b).max(1e-9);
    let off = |c: P| ((c[0] - a[0]) * (b[1] - a[1]) - (c[1] - a[1]) * (b[0] - a[0])).abs() / long;
    if v.arcs.iter().any(|c| off(c.centre) < TOUCH) {
        return true;
    }
    let Some(k) = (0..2).find(|k| near(a[*k], b[*k], 0.05)) else {
        return false;
    };
    let middle = [(v.x0 + v.x1) / 2.0, (v.y0 + v.y1) / 2.0][k];
    let (axis, at) = place_on(v, k, a[k]);
    let elsewhere = |w: &View| {
        (0..2).any(|j| {
            let there = w.arcs.iter().map(|c| place_on(w, j, c.centre[j]));
            there
                .into_iter()
                .any(|(b, m)| b == axis && near(m, at, 0.6))
        })
    };
    near(a[k], middle, 1.0) || views.iter().any(elsewhere)
}

/// Whether two middle lines, one level and one upright, each cross the whole view: the axes that a sheet measures from. One line
/// alone can be the only trace of a hole that the builder does not see.
fn axes(groups: &[Group], v: &View) -> bool {
    let lines = groups.iter().filter(|g| g.chain).flat_map(|g| &g.lines);
    let crosses = |k: usize| {
        let [low, high] = [[v.x0, v.x1], [v.y0, v.y1]][k];
        lines.clone().any(|l| {
            let level = near(l.0[1 - k], l.1[1 - k], 0.05) && inside(*l, v) > INSIDE;
            level && l.0[k].min(l.1[k]) < low - 1.0 && high + 1.0 < l.0[k].max(l.1[k])
        })
    };
    crosses(0) && crosses(1)
}

/// The question about the first line that goes on beyond a view and has no reason to. `cut`: a view is a section, and the line
/// where it is cut runs across another one. Comes back with what is passed over.
pub fn no_line_beyond(
    groups: &[Group],
    views: &[View],
    page: [f64; 4],
    cut: bool,
) -> Res<Vec<String>> {
    let edges = groups.iter().filter(|g| !g.dash).map(|g| g.width);
    let edges = edges.fold(0.0, f64::max);
    let mut over = Vec::new();
    for (i, v) in views.iter().enumerate() {
        let axes = axes(groups, v);
        let mut passed = false;
        for group in groups.iter().filter(|g| g.dash) {
            for line in &group.lines {
                let out = [line.0, line.1].map(|p| !v.holds(&p));
                if out == [false, false] || inside(*line, v) < INSIDE {
                    continue;
                }
                let rule = if !group.chain && group.width < edges {
                    "a dashed line that goes on beyond its view"
                } else if group.chain
                    && !(cut && out == [true, true])
                    && !has_round(*line, i, views)
                {
                    if axes && out == [true, true] {
                        passed = true;
                        continue;
                    }
                    "a middle line where no round is"
                } else {
                    continue;
                };
                let b = super::page::bounds(&[line.0, line.1]);
                return Err(stop(rule, &place(b, page)));
            }
        }
        if passed {
            over.push(format!(
                "the two middle lines across the whole of {}, where no round is (if a hole belongs there, this is not the whole part)",
                v.called()
            ));
        }
    }
    Ok(over)
}
