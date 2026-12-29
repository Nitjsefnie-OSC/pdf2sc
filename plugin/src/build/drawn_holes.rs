//! Holes that a sheet draws in another width of line than the outline (#201): whole circles in the material of a view become
//! edges of it, so that each one needs a size like every other hole. A thin circle stays what it is: named, and not built.
//! Provenance: original code; plane geometry. The rule is docs/decisions/201-more-sheets-read.md.

use super::Given;
use super::frame::without_frame;
use super::heaps::{Heap, heaps};
use super::outer::{Loop, outer_loop};
use super::page::{Arc, Bounds, Group, MOST, P, TOUCH, View, dist, outlines};
use super::unplaced::{is_round, own};
use super::views::at_places;
use super::windows::crossings;
use crate::file::Kind;

/// Of the width of the outline. The thin lines of a sheet are about half as wide as its outlines.
const LEAST: f64 = 0.6;

/// A view of the part, which a length of the sheet stands at.
struct Around {
    view: View,
    of: Loop,
}

fn views(outline: &Group, sizes: &[Given]) -> Vec<Around> {
    let mut all = heaps(outline);
    let has_length = |s: &Given, h: &Heap| s.kind == Kind::Length && at_places(s, h);
    all.retain(|h| sizes.iter().any(|s| has_length(s, h)));
    let views = all.into_iter().map(|h| View::new(h.lines, &h.arcs));
    let around = |view: View| {
        let of = outer_loop(&view).ok()?;
        Some(Around { view, of })
    };
    views.filter_map(around).collect()
}

impl Around {
    /// Whether all of the circle is inside of the outline.
    fn has(&self, c: &Arc) -> bool {
        (0..2).all(|k| {
            let all = crossings(&self.of, 1 - k, c.centre[1 - k]);
            let before = all.iter().filter(|at| **at < c.centre[k]).count();
            before % 2 == 1 && all.iter().all(|at| (at - c.centre[k]).abs() > c.radius)
        })
    }

    /// Whether an edge of the view ends in the circle, as in one around a detail.
    fn has_edge_in(&self, c: &Arc) -> bool {
        let inside = |p: &P| dist(*p, c.centre) < c.radius + TOUCH;
        self.view.lines.iter().any(|(a, b)| inside(a) || inside(b))
    }
}

/// Takes the circles that are holes from the other groups into the one of the outlines.
pub fn with_holes(groups: &mut [Group], sizes: &[Given], page: Bounds) {
    let Ok(outline) = outlines(groups, sizes) else {
        return;
    };
    if outline.lines.len() > MOST || outline.arcs.len() > MOST / 4 {
        return;
    }
    let width = outline.width;
    let is_outline = |g: &Group| !g.dash && g.width == width;
    let could = |g: &Group| {
        let share = g.width / width;
        !g.dash && g.width != width && (LEAST..=1.0 / LEAST).contains(&share)
    };
    let whole = |g: &Group| g.arcs.iter().any(Arc::whole);
    if !groups.iter().any(|g| could(g) && whole(g)) {
        return;
    }
    let views = views(&without_frame(outline, groups, sizes, page).0, sizes);
    let all: Vec<Arc> = groups.iter().flat_map(|g| &g.arcs).copied().collect();
    // The round of a thread, a countersink or a symbol has another circle about its middle; the line through the middles of
    // some holes has these on it, and a circle around a detail has them in it.
    let alone = |c: &Arc| {
        let near = |o: &&Arc| dist(o.centre, c.centre) < c.radius + TOUCH;
        all.iter().filter(near).count() == 1
    };
    let marked = |c: &Arc| {
        let one = View::new(Vec::new(), &[*c]);
        sizes.iter().any(|s| is_round(s) && own(&one, s).is_some())
    };
    // A number in a circle has a line that leads to it, and is no hole.
    let led = |c: &Arc| {
        let on = |p: &P| (dist(*p, c.centre) - c.radius).abs() < TOUCH;
        let mut lines = groups.iter().filter(|g| !g.dash).flat_map(|g| &g.lines);
        lines.any(|(a, b)| on(a) || on(b))
    };
    let is_hole = |c: &Arc| {
        let inside = |v: &Around| v.has(c) && !v.has_edge_in(c);
        c.whole() && alone(c) && views.iter().any(inside) && (marked(c) || !led(c))
    };
    let take: Vec<Vec<bool>> = groups
        .iter()
        .map(|g| g.arcs.iter().map(|c| could(g) && is_hole(c)).collect())
        .collect();
    let mut holes = Vec::new();
    for (g, take) in groups.iter_mut().zip(take) {
        let mut take = take.into_iter();
        g.arcs.retain(|c| {
            let taken = take.next().unwrap_or(false);
            holes.extend(taken.then_some(*c));
            !taken
        });
    }
    for g in groups.iter_mut() {
        if is_outline(g) {
            g.arcs.append(&mut holes);
        }
        g.arcs.iter_mut().enumerate().for_each(|(id, c)| c.id = id);
    }
}
