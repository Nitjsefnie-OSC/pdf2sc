//! The lines of the views for the net (#362): each level line, and each round or cut corner as the square corner that it was cut from. A
//! circle is the square around it. From the side both show the same lines.
//! Provenance: original code; plane geometry.

use super::super::page::{Arc, Line, P, View, dist, near};
use super::super::sides::place_on;
use super::super::{Res, Stop, stop};
use std::f64::consts::{FRAC_PI_2, TAU};

pub const SLANTED: &str = "a slanted face between places of different height";
pub const STRANGE: &str = "a shape that is not made of places of different height";

/// Points: two lines at one place.
pub const ONE: f64 = 0.5;
/// Points: how far the end of a full line may be from its place.
pub const END: f64 = 0.7;
/// Points: how far a line may be from level.
const LEVEL: f64 = 0.1;
/// How far an end of a round may be from a quarter of the circle, as a part of a quarter.
const TURN: f64 = 0.02;

/// A piece of a line on the page, at one place along the paper's k.
pub struct Piece {
    pub view: usize,
    pub k: usize,
    pub at: f64,
    pub ends: [f64; 2],
    pub seen: bool,
}

/// A corner that is round or cut, on the page.
pub struct Square {
    pub view: usize,
    pub corner: P,
    /// Where the round or the cut begins and ends: the first end is as high as the corner, the other one right above or below it.
    pub ends: [P; 2],
    /// None: it is cut straight.
    pub arc: Option<Arc>,
}

pub fn strange(v: &View) -> Stop {
    stop(STRANGE, v.called())
}

fn piece(view: usize, a: P, b: P, seen: bool) -> Option<Piece> {
    let k = (0..2).find(|k| near(a[*k], b[*k], LEVEL))?;
    let (p, q) = (a[1 - k], b[1 - k]);
    Some(Piece {
        view,
        k,
        at: (a[k] + b[k]) / 2.0,
        ends: [p.min(q), p.max(q)],
        seen,
    })
}

/// The quarters of a round, each as the corner that it was cut from.
fn quarters(view: usize, v: &View, arc: &Arc) -> Res<Vec<Square>> {
    let from = if arc.whole() { 0.0 } else { arc.from };
    let (first, many) = (from / FRAC_PI_2, arc.sweep.min(TAU) / FRAC_PI_2);
    let is_quarter = |x: f64| near(x, x.round(), TURN);
    if !is_quarter(first) || !is_quarter(many) || many.round() < 1.0 {
        return Err(strange(v));
    }
    let (first, many) = (first.round() as i64, many.round() as i64);
    let quarter = |i: i64| {
        let [p, q] = [i, i + 1].map(|i| arc.toward(i as f64 * FRAC_PI_2));
        let corner = [0, 1].map(|k| p[k] + q[k] - arc.centre[k]);
        let ends = if near(p[1], corner[1], 1e-6) {
            [p, q]
        } else {
            [q, p]
        };
        Square {
            view,
            corner,
            ends,
            arc: Some(*arc),
        }
    };
    Ok((first..first + many).map(quarter).collect())
}

/// The square corner that a slanted line cuts off: a line runs toward it from beyond each of the two ends.
fn cut(view: usize, v: &View, (a, b): &Line) -> Option<Square> {
    let runs_on = |end: P, corner: P, k: usize| {
        let away = |p: P, q: P| {
            near(p[1 - k], end[1 - k], 0.3)
                && near(q[1 - k], end[1 - k], 0.3)
                && dist(p, end) < END
                && (q[k] - end[k]) * (corner[k] - end[k]) < 0.0
        };
        v.lines.iter().any(|l| away(l.0, l.1) || away(l.1, l.0))
    };
    let square = |level: P, upright: P| {
        let corner = [upright[0], level[1]];
        let fits = runs_on(level, corner, 0) && runs_on(upright, corner, 1);
        fits.then_some(Square {
            view,
            corner,
            ends: [level, upright],
            arc: None,
        })
    };
    match (square(*a, *b), square(*b, *a)) {
        (Some(one), None) | (None, Some(one)) => Some(one),
        _ => None,
    }
}

/// Whether nothing is drawn between a corner and the round or the line that cuts it off.
fn is_free(v: &View, s: &Square) -> bool {
    let [level, upright] = s.ends;
    let far = [level[0], upright[1]];
    // From the middle of the round (0, 0) to the corner (1, 1).
    let share = |p: P| [0, 1].map(|k| (p[k] - far[k]) / (s.corner[k] - far[k]));
    let size = (s.corner[0] - far[0])
        .abs()
        .min((s.corner[1] - far[1]).abs());
    let more = 0.4 / size.max(0.4);
    let within = |p: P| {
        let [x, y] = share(p);
        let beyond = match s.arc {
            Some(_) => x.hypot(y) > 1.0 + more,
            None => x + y > 1.0 + more,
        };
        beyond && x > 0.0 && y > 0.0 && x < 1.0 + more / 2.0 && y < 1.0 + more / 2.0
    };
    let along = |l: &Line| -> Vec<P> {
        let at = |i: u32| [0, 1].map(|k| l.0[k] + (l.1[k] - l.0[k]) * f64::from(i) / 64.0);
        (0..=64).map(at).collect()
    };
    let around = |c: &Arc| -> Vec<P> {
        (0..=64)
            .map(|i| c.at(c.sweep * f64::from(i) / 64.0))
            .collect()
    };
    let lines = v.lines.iter().chain(&v.dashed).flat_map(along);
    // Rounds about one middle lie in each other as the squares around them do.
    let other = |c: &&Arc| s.arc.is_none_or(|a| dist(a.centre, c.centre) > 0.3);
    let mut spots = lines.chain(v.arcs.iter().filter(other).flat_map(around));
    !spots.any(within)
}

/// All lines of the views that the net is made of, and the corners that are not square.
pub fn squared(views: &[View]) -> Res<(Vec<Piece>, Vec<Square>)> {
    let (mut pieces, mut squares) = (Vec::new(), Vec::new());
    for (i, v) in views.iter().enumerate() {
        // A round that only dashed lines show has its floor or its mouth where no view looks.
        if !v.dashed_arcs.is_empty() {
            return Err(strange(v));
        }
        for (lines, seen) in [(&v.lines, true), (&v.dashed, false)] {
            for l in lines.iter().filter(|l| dist(l.0, l.1) > 0.05) {
                match piece(i, l.0, l.1, seen) {
                    Some(piece) => pieces.push(piece),
                    None => {
                        let square = cut(i, v, l).filter(|_| seen);
                        squares.push(square.ok_or_else(|| stop(SLANTED, v.called()))?);
                    }
                }
            }
        }
        for arc in &v.arcs {
            squares.extend(quarters(i, v, arc)?);
        }
    }
    if let Some(s) = squares.iter().find(|s| !is_free(&views[s.view], s)) {
        return Err(strange(&views[s.view]));
    }
    let sides = squares.iter().filter(|s| s.arc.is_none());
    for s in sides {
        without_cut(views, s, &mut pieces)?;
    }
    for s in &squares {
        let sides = s
            .ends
            .iter()
            .filter_map(|e| piece(s.view, *e, s.corner, true));
        pieces.extend(sides);
    }
    Ok((joined(pieces), squares))
}

/// Full lines that go on in one another are one: where a round begins there is no place of the net.
fn joined(pieces: Vec<Piece>) -> Vec<Piece> {
    let (mut left, mut out): (Vec<Piece>, Vec<Piece>) = pieces.into_iter().partition(|p| p.seen);
    left.sort_by(|a, b| a.ends[0].total_cmp(&b.ends[0]));
    let mut full: Vec<Piece> = Vec::new();
    for p in left {
        let goes_on = |q: &&mut Piece| {
            (q.view, q.k) == (p.view, p.k) && near(q.at, p.at, 0.3) && p.ends[0] < q.ends[1] + END
        };
        match full.iter_mut().find(goes_on) {
            Some(q) => q.ends[1] = q.ends[1].max(p.ends[1]),
            None => full.push(p),
        }
    }
    out.extend(full);
    out
}

/// Where a straight cut begins and ends the other views have an edge, which the square corner does not have.
fn without_cut(views: &[View], s: &Square, pieces: &mut Vec<Piece>) -> Res<()> {
    let v = &views[s.view];
    let gone = [0, 1].map(|k| place_on(v, k, s.ends[k][k]));
    let there = |p: &Piece| {
        let (axis, at) = place_on(&views[p.view], p.k, p.at);
        gone.iter().any(|g| g.0 == axis && near(g.1, at, ONE))
    };
    // Another edge at the same place could be lost with it.
    if pieces.iter().any(|p| p.view == s.view && there(p)) {
        return Err(strange(v));
    }
    pieces.retain(|p| !there(p));
    Ok(())
}
