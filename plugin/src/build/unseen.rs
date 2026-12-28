//! A hole or a bore that only the view of its end shows, without a word about its depth (#201). It goes through, and its size
//! says "check this:", as on a part with one view (#207). It stays a question when anything on the sheet speaks against it.
//! Also the diameters of a turned part that stand beside the view of its end.
//! Provenance: original code; plane geometry. The rule is docs/decisions/201-always-a-file.md.

use super::diameters::Diameters;
use super::num::sizes_in;
use super::outer::Loop;
use super::page::{Arc, Line, P, TOUCH, View, near};
use super::places::{Round, Solver};
use super::sides::{page_at, runs, toward};
use super::speaks::speaks_of_a_depth;
use super::walls::{NEAR, NO_DEPTH_AT_ALL, both_walls, reach};
use super::windows::crossings;
use super::{Given, Res, Stop, stop};
use crate::file::{File, Kind};
use crate::short;
use std::collections::BTreeSet;

/// How the text of `assumed` about such a hole ends. The importer and the page mark its size by it.
pub const ONLY_END: &str = "only the view of its end shows it for sure";
/// Another circle about the same middle: a step, and nobody knows how deep it is.
pub const NO_STEP: &str = "a counterbore without its depth";
/// Points: a floor is so far from both faces.
const INSIDE: f64 = 1.0;

fn taken(given: &Given) -> String {
    let hole = given.name();
    format!("the hole {hole} goes through: nothing beside its size says so, and {ONLY_END}")
}

/// `why`: what speaks against it, as the page can say it behind "But".
fn question(given: &Given, why: &str) -> Stop {
    stop(NO_DEPTH_AT_ALL, &format!("{}; {why}", given.name()))
}

/// The views of the ends of a turned part.
fn ends(views: &[View], side: usize) -> impl Iterator<Item = &View> {
    let others = views.iter().enumerate().filter(move |(i, _)| *i != side);
    others.map(|(_, v)| v)
}

fn has_circle(v: &View, r: f64) -> bool {
    let is = |c: &Arc| c.whole() && near(c.radius, r, TOUCH);
    v.arcs.iter().any(is)
}

/// Whether a diameter with its dimension line here belongs to a circle of an end view: it is as wide, and right above, below
/// or beside it.
pub fn beside_an_end(views: &[View], side: usize, middle: P, r: f64) -> bool {
    let level = |c: &Arc| (0..2).any(|k| near(c.centre[k], middle[k], 1.0));
    ends(views, side).any(|v| has_circle(v, r) && v.arcs.iter().any(level))
}

/// The bore that each end view shows and the side view does not, on a sheet without any hidden line, and what was taken for it.
/// `narrowest`: the least radius of the outside, in mm. `section`: the side view is one, and would show the bore. None when
/// there is no such bore, or when it can be something else.
pub fn unseen_bore<'a>(
    views: &[View],
    side: usize,
    known: &Diameters<'a>,
    narrowest: f64,
    section: bool,
) -> Res<Option<(&'a Given, Option<String>)>> {
    let bare = |v: &View| v.dashed.is_empty() && v.dashed_arcs.is_empty();
    let not_shown = known.not_shown();
    let Some(first) = not_shown.first() else {
        return Ok(None);
    };
    let (r, given) = (first.on_page, first.given);
    let is_bore = views.len() > 1
        && views.iter().all(bare)
        && ends(views, side).all(|v| not_shown.iter().all(|k| has_circle(v, k.on_page)))
        && given.depth.is_none()
        && given.value / 2.0 < narrowest;
    if !is_bore {
        return Ok(None);
    }
    let alike = not_shown.iter().all(|k| k.given.value == given.value);
    if not_shown.iter().any(|k| k.given.through) {
        return Ok(alike.then_some((given, None)));
    }
    if section {
        return Ok(None);
    }
    // Each circle of an end is the bore, the outside of its thread, or an edge that the side view has too.
    let middle = (views[side].y0 + views[side].y1) / 2.0;
    let outside = given.tap.as_ref().map(|t| r * t.major / given.value);
    let known = |c: &Arc| {
        let mut edges = views[side].lines.iter().flat_map(|(a, b)| [a, b]);
        let is = |at: f64| near(c.radius, at, TOUCH);
        is(r) || outside.is_some_and(is) || edges.any(|p| is((p[1] - middle).abs()))
    };
    let all_known = ends(views, side).all(|v| v.arcs.iter().all(known));
    if given.wider || !alike || !all_known {
        return Err(stop(NO_STEP, &given.name()));
    }
    Ok(Some((given, Some(taken(given)))))
}

/// What is taken for a hole of a plate or a block that no other view shows for sure, or the question that is left.
/// `hatched`: the view that is a section.
pub fn hole(
    solver: &Solver,
    loops: &[Loop],
    hatched: Option<usize>,
    view: usize,
    round: &Round,
) -> Res<String> {
    let given = &solver.sizes[round.given];
    let deep = toward(solver.views[view].role).0;
    let walls = reach(round.arc.radius, Some(given));
    let same_way = |v: &View| toward(v.role).0 == deep;
    let middle = [0, 1].map(|j| solver.on(view, j, round.arc.centre[j]));
    for (n, v) in solver.views.iter().enumerate().filter(|(_, v)| same_way(v)) {
        let here = |c: &&Arc| {
            let same = |m: usize| {
                let (axis, at) = solver.on(n, m, c.centre[m]);
                middle.iter().any(|q| q.0 == axis && near(q.1, at, 1.0))
            };
            c.whole() && same(0) && same(1)
        };
        let own = |c: &Arc| walls[0] - NEAR < c.radius && c.radius < walls[1] + NEAR;
        let seen = || v.arcs.iter().filter(here);
        let hidden = || v.dashed_arcs.iter().filter(here);
        // A wider circle that is seen is a hole of its own, and is asked about there.
        let inner = seen().any(|c| !own(c) && c.radius < walls[0]);
        if given.wider || inner || hidden().any(|c| !own(c)) {
            return Err(stop(NO_STEP, &given.name()));
        }
        if n != view && !seen().chain(hidden()).any(own) {
            let why = format!("{} does not show it", v.called());
            return Err(question(given, &why));
        }
    }
    let bare = |v: &View| v.dashed.is_empty() && v.dashed_arcs.is_empty();
    let has_hidden = !solver.views.iter().all(bare);
    for (i, w) in solver.views.iter().enumerate() {
        let Some(k) = (0..2).find(|k| runs(w.role)[1 - k].0 == deep) else {
            continue;
        };
        let axis = runs(w.role)[k].0;
        let Some((_, along)) = middle.iter().find(|q| q.0 == axis) else {
            continue;
        };
        let at = page_at(w, k, *along);
        let is_wall = |x: f64| {
            let off = (x - at).abs();
            walls[0] - NEAR < off && off < walls[1] + NEAR
        };
        if loops[i].corners().iter().any(|c| is_wall(c.at[k])) {
            let why = format!("the outline of {} has a step as wide as it", w.called());
            return Err(question(given, &why));
        }
        let mut lines = w.dashed.clone();
        if hatched == Some(i) {
            lines.extend(&w.lines);
        }
        let faces = crossings(&loops[i], k, at);
        let ends_inside = |l: &Line| {
            let inside = |at: f64| {
                let within = |f: &[f64; 2]| f[0] + INSIDE < at && at < f[1] - INSIDE;
                faces.as_chunks::<2>().0.iter().any(within)
            };
            let level = near(l.0[k], l.1[k], 0.05);
            let (low, high) = (l.0[k].min(l.1[k]), l.0[k].max(l.1[k]));
            let crosses = low < at + walls[0] / 2.0 && high > at - walls[0] / 2.0;
            !level && crosses && (inside(l.0[1 - k]) || inside(l.1[1 - k]))
        };
        let whole = both_walls(&lines, &loops[i], (k, at), walls, &|_| true);
        let has_wall = lines
            .iter()
            .any(|l| near(l.0[k], l.1[k], 0.05) && is_wall(l.0[k]));
        if lines.iter().any(ends_inside) || has_wall && !whole {
            let why = format!("a line in {} ends inside the part there", w.called());
            return Err(question(given, &why));
        }
        if has_hidden && !whole && hatched != Some(i) {
            let why = format!(
                "the drawing has hidden lines, and {} shows none of it",
                w.called()
            );
            return Err(question(given, &why));
        }
        // Two blind holes from both faces, at one height, draw the same lines as one that goes through.
        let from_behind = |(n, v): (usize, &View)| {
            let beside = |c: &Arc| {
                let m = (0..2).find(|m| solver.on(n, *m, 0.0).0 == axis);
                m.is_some_and(|m| {
                    let off = page_at(w, k, solver.on(n, m, c.centre[m]).1) - at;
                    off.abs() < c.radius + walls[1]
                })
            };
            same_way(v) && v.dashed_arcs.iter().any(beside)
        };
        if solver.views.iter().enumerate().any(from_behind) {
            let why = format!("a hidden circle can have drawn its lines in {}", w.called());
            return Err(question(given, &why));
        }
    }
    Ok(taken(given))
}

/// Whether a text of the sheet speaks of a depth that no hole has: it can be the one of a hole that was taken as one that goes
/// through. `skip`: the sizes of what is not built.
pub fn no_word_against(file: &File, skip: &BTreeSet<usize>, assumed: &[String]) -> Res<()> {
    let taken = assumed.iter().filter(|t| t.ends_with(ONLY_END));
    for hole in taken.filter_map(|t| sizes_in(t).next()) {
        let sizes = file.dimensions.iter().enumerate();
        let sizes = sizes.filter(|(i, d)| match d.kind {
            Kind::Note => d.belongs_to.is_none(),
            // What stands at another hole is about that one.
            Kind::Diameter | Kind::Radius => *i == hole,
            Kind::Length | Kind::Angle => true,
        });
        let sizes = sizes.filter(|(i, _)| !skip.contains(i));
        let texts = sizes.flat_map(|(_, d)| [&d.text, &d.words]).flatten();
        let mut texts = texts.chain(&file.texts).map(String::as_str);
        if let Some(text) = texts.find(|t| speaks_of_a_depth(t)) {
            // In braces stands the number of a size.
            let text = short(text, 40).replace(['{', '}'], " ");
            let why = format!("on the drawing stands \"{text}\"");
            return Err(stop(NO_DEPTH_AT_ALL, &format!("{{{hole}}}; {why}")));
        }
    }
    Ok(())
}
