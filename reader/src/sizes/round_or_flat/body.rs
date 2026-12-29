//! The piece of a view that a size measures across: between two equal edges, with an end or a shoulder. And what stands around it.
//! Provenance: original code; plane geometry.

use super::super::geometry::Area;
use super::super::ground::{Ground, Ink};
use super::super::pairs::Pair;
use super::lines::view_of;
use super::rows::{GAP, Part, Rows, SLIP, away, between, common, drawn_at, joined, share};
use std::collections::HashSet;

/// Points: an extension line begins no farther from the edge that it belongs to.
const BESIDE: f64 = 9.0;
/// Points: how far an extension line goes on behind its dimension line.
const BEHIND: f64 = 14.0;
/// Slanted lines on each side of a bore: then its wall is hatched.
const HATCHES: usize = 3;

pub struct Body {
    /// From edge to edge, and along the view.
    pub u: Part,
    pub v: Part,
    /// Its edges are hidden lines.
    pub hidden: bool,
    /// The outline that it lies in, when it is no outline itself.
    pub inside: Option<Part>,
    /// The wall around it is hatched.
    pub cut: bool,
    /// The box around the view that it belongs to, in u and v.
    pub view: Area,
}

impl Body {
    pub fn middle(&self) -> f64 {
        (self.u[0] + self.u[1]) / 2.0
    }

    pub fn long(&self) -> f64 {
        self.u[1] - self.u[0]
    }

    /// The outline of the part itself, in full lines.
    pub fn is_outline(&self) -> bool {
        !self.hidden && self.inside.is_none()
    }

    /// Does it lie in the middle of the outline around it?
    pub fn is_even(&self) -> bool {
        let even = |o: Part| (o[0] + o[1] - 2.0 * self.middle()).abs() < 2.0 * SLIP;
        self.inside.is_some_and(even)
    }
}

/// The two places of a dimension in u, the lower one first, and its v.
pub fn ends_of(rows: &Rows, d: &Pair) -> (Part, f64) {
    let [p, q] = [d.p, d.q].map(|p| rows.local(p));
    ([p[0].min(q[0]), p[0].max(q[0])], (p[1] + q[1]) / 2.0)
}

/// From the dimension line to the far end of its extension lines.
pub fn reach(rows: &Rows, u: Part, v: f64) -> Part {
    let mut out = [v, v];
    for at in u {
        for r in between(&rows.extensions, at - SLIP, at + SLIP) {
            if away(r.part, v) < BEHIND {
                out = [out[0].min(r.part[0]), out[1].max(r.part[1])];
            }
        }
    }
    out
}

/// An end or a shoulder at one end of these edges. The corners there can be round or cut.
fn is_closed(rows: &Rows, u: Part, v: Part, hidden: bool) -> bool {
    let corner = 0.25 * (u[1] - u[0]);
    let own = [u[0] + corner, u[1] - corner];
    let more = corner.min(0.5 * (v[1] - v[0])) + 1.5;
    let near = |at: f64| (at - v[0]).abs() < more || (at - v[1]).abs() < more;
    let full = rows.whole.iter();
    let mut full = full.filter(|(at, _)| near(*at));
    full.any(|(_, part)| part[0] <= own[0] && part[1] >= own[1])
        || (hidden
            && rows.faces.iter().any(|r| {
                r.ink == Ink::Dash && near(r.at) && r.part[0] <= own[0] && r.part[1] >= own[1]
            }))
}

/// The smallest closed outline that goes around these edges on both sides, by its two edges.
fn outline_around(rows: &Rows, u: Part, v: Part) -> Option<Part> {
    let is_edge = |at: f64| share(&drawn_at(&rows.sides, at, Ink::Full), v) > 0.5;
    let wider = rows.whole.iter().map(|(_, part)| *part);
    let wider = wider.filter(|p| p[0] < u[0] - 1.0 && p[1] > u[1] + 1.0);
    let mut all: Vec<Part> = wider.collect();
    all.sort_by(|a, b| (a[1] - a[0]).total_cmp(&(b[1] - b[0])));
    all.dedup_by(|a, b| a == b);
    all.into_iter().find(|p| is_edge(p[0]) && is_edge(p[1]))
}

pub fn is_hatched(rows: &Rows, outer: Part, u: Part, v: Part) -> bool {
    let count = |wall: Part| {
        let in_wall = |l: &&[[f64; 2]; 2]| {
            let m = [0, 1].map(|k| (l[0][k] + l[1][k]) / 2.0);
            wall[0] < m[0] && m[0] < wall[1] && v[0] < m[1] && m[1] < v[1]
        };
        rows.slants.iter().filter(in_wall).count()
    };
    count([outer[0], u[0]]) >= HATCHES && count([u[1], outer[1]]) >= HATCHES
}

/// What this dimension measures across, when that is such a piece.
pub fn body_of(rows: &Rows, ground: &Ground, aside: &HashSet<usize>, d: &Pair) -> Option<Body> {
    let (u, v0) = ends_of(rows, d);
    let reach = reach(rows, u, v0);
    // Where its extension lines end at the part.
    let far = if v0 - reach[0] > reach[1] - v0 {
        reach[0]
    } else {
        reach[1]
    };
    let mut best: Option<(f64, Part, bool)> = None;
    for (hidden, ink) in [(false, Ink::Full), (true, Ink::Dash)] {
        let both = u.map(|at| drawn_at(&rows.sides, at, ink));
        for part in common(&both[0], &both[1]) {
            let off = away(part, far).min(away(part, v0));
            if part[1] - part[0] > 1.5
                && off < BESIDE
                && best.is_none_or(|b| off < b.0 - 0.5)
                && is_closed(rows, u, part, hidden)
            {
                best = Some((off, part, hidden));
            }
        }
    }
    let (_, v, hidden) = best?;
    let inside = outline_around(rows, u, v);
    let around = inside.unwrap_or(u);
    let own = |at: f64| {
        let near = between(&rows.sides, at - SLIP, at + SLIP).iter();
        near.filter(|r| r.ink == Ink::Full && r.part[0] < v[1] && r.part[1] > v[0])
    };
    let from: Vec<usize> = around.into_iter().flat_map(own).map(|r| r.line).collect();
    let view = rows.local_box(view_of(ground, aside, &from));
    let cut = inside.is_some_and(|o| is_hatched(rows, o, u, v));
    Some(Body {
        u,
        v,
        hidden,
        inside,
        cut,
        view,
    })
}

/// Does a centre line run through this place, along all of `own`? It is drawn as one, or it goes on over both ends of the view, as
/// no edge of a part does. Gives from where to where it goes.
pub fn centre_line(rows: &[super::rows::Row], place: f64, own: Part, view: Part) -> Option<Part> {
    let near = between(rows, place - SLIP, place + SLIP);
    let chain = drawn_at(rows, place, Ink::Chain);
    if share(&chain, own) > 0.6 {
        let its = chain.iter().filter(|p| p[0] < own[1] && p[1] > own[0]);
        return its.copied().reduce(|a, b| [a[0], b[1]]);
    }
    // Long and short pieces with gaps between them, or one thin line.
    let pieces = joined(near.iter().map(|r| r.part).collect(), GAP);
    let line = joined(pieces.clone(), 6.0);
    let goes_on = |p: &&Part| p[0] < view[0] - 1.0 && p[1] > view[1] + 1.0;
    let line = line.iter().find(goes_on)?;
    (share(&pieces, own) > 0.5).then_some(*line)
}
