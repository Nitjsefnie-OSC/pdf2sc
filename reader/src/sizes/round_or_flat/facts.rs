//! What a drawing says about one piece of a view: is it round, or flat?
//! Provenance: original code; how a round part looks from its side and from its end is common practice, as on the published sheets in
//! tests/public.

use super::super::ground::{Ground, Ink};
use super::super::leaders::Circle;
use super::body::{Body, centre_line, is_hatched};
use super::lines::view_of;
use super::rows::{Part, Rows, alike, away, between, common, share};
use super::words::Words;
use crate::shapes::{Point, distance};
use std::collections::HashSet;
use std::f64::consts::PI;

/// Of the 6.28 of a full circle.
const WHOLE: f64 = 6.2;

/// The facts, each by itself. What they are worth together is said in mod.rs.
#[derive(Clone, Copy, Debug, Default)]
pub struct Facts {
    /// A centre line runs through its middle.
    pub axis: bool,
    /// A round just as wide is drawn in line with it.
    pub circle: bool,
    /// A round view stands in line with it, though none of its rounds is as wide.
    pub end_view: bool,
    /// Another step on the same middle is a diameter.
    pub beside: bool,
    /// Words such as TURN.
    pub word: bool,
    /// A thread is on the same middle.
    pub thread: bool,
    /// The view gets wider or narrower in even steps, or it is a hidden piece in the middle of the view.
    pub even: bool,
    /// A hole on the centre line, seen from above, which can be the reason for that line.
    pub hole: bool,
    /// Its end is drawn, and has two flat sides that far apart.
    pub flat_end: bool,
    /// Two such sides on the same centre line. They are its end, or another piece of a view that is drawn broken: nobody can tell.
    pub flat_in_line: bool,
    /// Something else that a round part does not have.
    pub flat: bool,
    /// The centre line runs along the dimension: it is a length on a part that can be round.
    pub lengthwise: bool,
}

pub struct Sheet<'a> {
    pub ground: &'a Ground,
    pub rows: &'a Rows,
    pub aside: &'a HashSet<usize>,
    pub circles: &'a [Circle],
    pub words: Words,
    /// Where the arrows of the threads point.
    pub threads: &'a [Point],
}

/// Other edges next to this piece, even about the same middle: a shaft in steps.
fn has_steps(rows: &Rows, b: &Body) -> bool {
    let twice = 2.0 * b.middle();
    let left = between(&rows.sides, b.view[0] - 1.0, b.middle() - 1.0).iter();
    left.filter(|r| r.ink == Ink::Full && (r.at - b.u[0]).abs() > 1.0)
        .any(|r| {
            let next = (r.part[1] - b.v[0]).abs() < 1.5 || (r.part[0] - b.v[1]).abs() < 1.5;
            next && r.part[1] - r.part[0] > 1.5
                && rows
                    .sides_at(twice - r.at, Ink::Full)
                    .iter()
                    .any(|p| alike(*p, r.part))
        })
}

/// Edges along the piece within its outline, as of a hexagon, or two thin lines from corner to corner, which say that a face is flat.
/// Two lines close to the outline are a thread.
fn has_flats(rows: &Rows, b: &Body, axis: bool) -> bool {
    let inner = between(&rows.sides, b.u[0] + 1.0, b.u[1] - 1.0).iter();
    let mut at: Vec<f64> = inner
        .filter(|r| r.ink == Ink::Full && share(&[r.part], b.v) > 0.8)
        .filter(|r| !(axis && (r.at - b.middle()).abs() < 1.0 && !alike(r.part, b.v)))
        .map(|r| r.at - b.middle())
        .collect();
    // In their order, as the sides are.
    let all = at.clone();
    rows.work.add(all.len());
    let has = |place: f64| {
        let next = all.partition_point(|o| *o <= place - 1.0);
        all.get(next).is_some_and(|o| *o < place + 1.0)
    };
    let is_thread = |off: f64| off.abs() > 0.35 * b.long() && has(-off);
    at.retain(|off| !is_thread(*off));
    // The bore of a part that is cut open.
    let ends = at.first().zip(at.last());
    let bore = ends.map(|(a, z)| [b.middle() + a, b.middle() + z]);
    if bore.is_some_and(|bore| is_hatched(rows, b.u, bore, b.v)) {
        at.clear();
    }
    let corner = |p: Point| {
        // An extension line can run a little into the edge.
        let near = |k: usize, ends: Part| ends.iter().position(|e| (p[k] - e).abs() < 4.0);
        near(0, b.u).zip(near(1, b.v))
    };
    let slants = rows
        .slants
        .iter()
        .filter_map(|l| corner(l[0]).zip(corner(l[1])));
    let slants: HashSet<bool> = slants
        .filter(|(c, d)| c.0 != d.0 && c.1 != d.1)
        .map(|(c, _)| c.0 == c.1)
        .collect();
    !at.is_empty() || slants.len() == 2
}

/// Two equal sides at both edges of the piece, outside of its view: they are its end, and that is not round. Comes back with whether
/// there are some with a centre line of their own, and some on that of the piece.
fn flat_ends(rows: &Rows, b: &Body, axis: Option<Part>) -> [bool; 2] {
    let sides = b.u.map(|at| rows.sides_at(at, Ink::Full));
    let view = [b.view[1], b.view[3]];
    let both = common(&sides[0], &sides[1]);
    rows.work
        .add(both.len() * (sides[0].len() + sides[1].len()));
    let mut out = [false; 2];
    if rows.work.is_too_much() {
        return out;
    }
    for p in both {
        let both = sides.iter().all(|s| s.iter().any(|q| alike(*q, p)));
        let other = p[0] > view[1] + 3.0 || p[1] < view[0] - 3.0;
        let one = axis.is_some_and(|a| a[0] < p[0] && a[1] > p[1]);
        out[usize::from(one)] |= both && other && p[1] - p[0] > 0.12 * b.long();
    }
    out
}

/// Another view beside this one shows the same piece, and not as wide: a round part is as wide from all sides.
fn has_other_width(s: &Sheet, b: &Body) -> bool {
    let rows = s.rows;
    let view = [b.view[1], b.view[3]];
    let shows = |r: &&super::rows::Row| {
        r.ink == Ink::Full
            && r.part[0] < b.v[0] + 1.0
            && r.part[1] > b.v[1] - 1.0
            && r.part[0] > view[0] - 1.5
            && r.part[1] < view[1] + 1.5
    };
    let before = between(&rows.sides, f64::MIN, b.view[0] - 3.0).iter();
    let behind = between(&rows.sides, b.view[2] + 3.0, f64::MAX).iter();
    let next = [before.rev().find(shows), behind.clone().find(shows)];
    next.into_iter().flatten().any(|r| {
        let other = rows.local_box(view_of(s.ground, s.aside, &[r.line]));
        let its: Vec<f64> = between(&rows.sides, other[0] - 0.5, other[2] + 0.5)
            .iter()
            .filter(shows)
            .map(|r| r.at)
            .collect();
        let wide = its.last().zip(its.first()).map_or(0.0, |(a, b)| a - b);
        alike([other[1], other[3]], view)
            && wide > 1.0
            && (wide - b.long()).abs() > 1.5_f64.max(0.02 * b.long())
    })
}

/// A round is drawn around the piece: it is a slot in the view of an end, whose centre line runs through it, or it stands in the
/// circle of an enlarged detail. No round part is seen from its side there.
fn is_in_a_round(s: &Sheet, b: &Body) -> bool {
    s.circles.iter().any(|c| {
        let centre = s.rows.local(c.centre);
        let holds = |u: f64, v: f64| distance(centre, [u, v]) < c.radius + 1.0;
        let all = b.u.iter().all(|u| b.v.iter().all(|v| holds(*u, *v)));
        c.sweep > PI && !c.dash && (centre[0] - b.middle()).abs() < 1.0 && all
    })
}

pub fn facts_of(s: &Sheet, b: &Body) -> Facts {
    let rows = s.rows;
    let (middle, long) = (b.middle(), b.long());
    let [u0, v0, u1, v1] = b.view;
    let axis = centre_line(&rows.sides, middle, b.v, [v0, v1]);
    let along = centre_line(&rows.faces, (b.v[0] + b.v[1]) / 2.0, b.u, [u0, u1]);
    let [flat_end, flat_in_line] = flat_ends(rows, b, axis);
    let mut out = Facts {
        axis: axis.is_some(),
        word: s.words.round,
        flat: s.words.flat || is_in_a_round(s, b),
        lengthwise: along.is_some() && axis.is_none(),
        flat_end,
        flat_in_line,
        even: if b.inside.is_some() {
            b.is_even()
        } else {
            has_steps(rows, b)
        },
        ..Facts::default()
    };
    for c in s.circles.iter().filter(|c| c.sweep > WHOLE) {
        let [u, v] = rows.local(c.centre);
        let on_middle = (u - middle).abs() < 1.0;
        let on_view = b.view[0] < u && u < b.view[2] && v0 < v && v < v1;
        let here = on_view && away(b.u, u) == 0.0 && away(b.v, v) == 0.0;
        if on_middle && !on_view {
            out.circle |= (c.radius - long / 2.0).abs() < 0.5_f64.max(0.01 * long);
            out.end_view |= !c.dash && c.radius > long / 2.0;
        } else if here && !c.dash && b.is_outline() {
            out.hole |= on_middle;
            out.flat |= !on_middle;
        }
    }
    if b.is_outline() {
        out.flat |= has_flats(rows, b, out.axis) || has_other_width(s, b);
    }
    out.thread = s.threads.iter().any(|tip| {
        let [u, v] = rows.local(*tip);
        let there = |at: f64| {
            let drawn = rows.sides_at(at, Ink::Full);
            drawn.iter().any(|p| away(*p, v) < 1.0)
        };
        away([v0, v1], v) < 1.0 && (u - middle).abs() > 1.0 && there(u) && there(2.0 * middle - u)
    });
    out
}

/// A round between the two extension lines of a dimension, which begin at it: the number can be its diameter.
pub fn round_between(s: &Sheet, u: Part, reach: Part) -> bool {
    let (middle, long) = ((u[0] + u[1]) / 2.0, u[1] - u[0]);
    s.circles.iter().any(|c| {
        let [x, y] = s.rows.local(c.centre);
        let near = away(reach, y) < 0.25 * long + 9.0;
        c.sweep > WHOLE
            && near
            && (x - middle).abs() < 1.0
            && (c.radius - long / 2.0).abs() < 0.5_f64.max(0.01 * long)
    })
}

/// Are both pieces of one view, on one middle, and not the same piece?
pub fn is_next(a: &Body, b: &Body) -> bool {
    let same = distance([a.view[0], a.view[1]], [b.view[0], b.view[1]]) < 3.0
        && distance([a.view[2], a.view[3]], [b.view[2], b.view[3]]) < 3.0;
    let other = (a.long() - b.long()).abs() > 1.0 || !alike(a.v, b.v);
    same && other && (a.middle() - b.middle()).abs() < 1.0
}
