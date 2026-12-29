//! Round brackets around a size that are drawn as curves and not written as letters: the size is only for reference (#60).
//! Provenance: port of `web/page/read-brackets.js`, of this repository. A bracket is known by its shape alone.

use super::geometry::{around, box_of};
use super::ground::{Ground, Shape};
use super::run::Run;
use crate::shapes::{Point, distance};
use std::collections::HashSet;

/// Strokes near one number: a place with more holds no brackets that could be told apart.
const MOST: usize = 200;
/// Letters: the height of the highest bracket around one number, and of one that is told all the same (#88).
const USUAL: f64 = 2.8;
const HIGHEST: f64 = 6.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bracket {
    /// Between two of them.
    Both,
    /// Only one was found, or a curve like one.
    One,
    /// Two stand a little away, or are much higher than the number.
    Far,
}

#[derive(Clone, Copy, PartialEq)]
enum Own {
    Drawn(Shape),
    Filled,
}

struct Stroke {
    own: Own,
    points: Vec<Point>,
}

/// The bow itself: `side` is -1 for "(" and 1 for ")".
struct Bow {
    side: i8,
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    own: Vec<Own>,
}

fn spots(a: Point, b: Point, em: f64) -> Vec<Point> {
    let n = (distance(a, b) / (0.05 * em)).ceil().max(1.0) as usize;
    (0..=n)
        .map(|i| [0, 1].map(|k| a[k] + (b[k] - a[k]) * i as f64 / n as f64))
        .collect()
}

/// Is the way around this shape shorter than `most`?
fn is_short(f: &[Point], most: f64) -> bool {
    let mut way = 0.0;
    (0..f.len()).all(|i| {
        way += distance(f[i], f[(i + 1) % f.len()]);
        way < most
    })
}

/// What is drawn at this place as rows of points, in the axes of the run. A bracket is up to `most` letters high.
fn strokes_in(ground: &Ground, r: &Run, area: super::geometry::Area, most: f64) -> Vec<Stroke> {
    let em = r.size;
    let more = most / USUAL;
    let mut out = Vec::new();
    for shape in ground.near.within(area) {
        let points = match shape {
            Shape::Line(i) => {
                let [a, b] = ground.lines[i].ends;
                (distance(a, b) < 2.6 * more * em).then(|| spots(r.local(a), r.local(b), em))
            }
            Shape::Arc(i) => {
                let arc = &ground.arcs[i];
                (arc.sweep < 2.6 && arc.radius * arc.sweep < 4.0 * more * em)
                    .then(|| arc.points(24).iter().map(|p| r.local(*p)).collect())
            }
        };
        if let Some(points) = points {
            let own = Own::Drawn(shape);
            out.push(Stroke { own, points });
        }
        if out.len() > MOST {
            return Vec::new();
        }
    }
    // A bracket can also be a filled shape, as the outline of a letter. A larger shape is none.
    for i in ground.shapes.within(area) {
        let f = &ground.fills[i];
        if f.len() > 4 && is_short(f, 9.0 * more * em) {
            let side =
                |k: usize| spots(r.local(f[k]), r.local(f[(k + 1) % f.len()]), em).into_iter();
            out.push(Stroke {
                own: Own::Filled,
                points: (0..f.len()).flat_map(side).collect(),
            });
        }
    }
    if out.len() > MOST { Vec::new() } else { out }
}

/// The strokes whose ends touch, as one shape each.
fn joined(strokes: Vec<Stroke>, em: f64) -> Vec<Vec<Stroke>> {
    let ends = |s: &Stroke| [s.points[0], s.points[s.points.len() - 1]];
    let touch = |a: &Stroke, b: &Stroke| {
        a.own != Own::Filled
            && b.own != Own::Filled
            && ends(a)
                .iter()
                .any(|p| ends(b).iter().any(|q| distance(*p, *q) < 0.06 * em))
    };
    let mut left = strokes;
    let mut out = Vec::new();
    while !left.is_empty() {
        let mut shape = vec![left.remove(0)];
        let mut i = 0;
        while i < shape.len() {
            let (more, rest) = left.into_iter().partition(|b| touch(&shape[i], b));
            left = rest;
            shape.extend::<Vec<Stroke>>(more);
            i += 1;
        }
        out.push(shape);
    }
    out
}

/// Is this shape a bracket?
fn bow(shape: &[Stroke], em: f64, most: f64) -> Option<Bow> {
    let points: Vec<Point> = shape.iter().flat_map(|s| s.points.clone()).collect();
    let [x0, y0, x1, y1] = box_of(&points);
    let (w, h) = (x1 - x0, y1 - y0);
    if h < 0.6 * em || h > most * em || w < 0.05 * h || w > 0.45 * h {
        return None;
    }
    // Where it is at each height, from its foot to its head. A gap makes it something else.
    let mut rows = [(0.0, 0_u32); 11];
    for [x, y] in &points {
        let row = &mut rows[((11.0 * (y - y0) / h) as usize).min(10)];
        row.0 += x;
        row.1 += 1;
    }
    if rows.iter().any(|(_, n)| *n == 0) {
        return None;
    }
    let at = rows.map(|(sum, n)| sum / f64::from(n));
    // The level ends of a square bracket: that one holds a second unit.
    let level = [y0, y1].iter().any(|y| {
        let end: Vec<Point> = points
            .iter()
            .copied()
            .filter(|p| (p[1] - y).abs() < 0.02 * h)
            .collect();
        let [from, _, to, _] = box_of(&end);
        to - from > 0.12 * h
    });
    if level || (at[0] - at[10]).abs() > 0.12 * h {
        return None;
    }
    let bend = |i: usize| (at[0] + at[10]) / 2.0 - at[i];
    let deep = bend(5);
    // The bend of a round, not the corner of an arrow or of a V.
    let round = |i: usize| (0.5..=1.15).contains(&(bend(i) / deep));
    if !(0.05 * h..=0.4 * h).contains(&deep.abs()) || !round(2) || !round(8) {
        return None;
    }
    Some(Bow {
        side: if deep > 0.0 { -1 } else { 1 },
        x0,
        x1,
        y0,
        y1,
        own: shape.iter().map(|s| s.own).collect(),
    })
}

/// Do its two ends lie free? The round corner of a part goes on into its edges.
fn free(ground: &Ground, r: &Run, b: &Bow) -> bool {
    let x = if b.side < 0 { b.x1 } else { b.x0 };
    let e = 0.08 * r.size;
    [b.y0, b.y1].iter().all(|y| {
        let p = r.corner(x, *y);
        !ground.near.within(around(p, e)).into_iter().any(|shape| {
            let ends = match shape {
                Shape::Line(i) => ground.lines[i].ends,
                Shape::Arc(i) => ground.arcs[i].ends,
            };
            !b.own.contains(&Own::Drawn(shape)) && ends.iter().any(|q| distance(*q, p) < 2.0 * e)
        })
    })
}

/// The brackets up to `more` letters beside a run, on its row or on both rows of its limits, and up to `most` letters high.
fn bows_in(ground: &Ground, r: &Run, more: f64, most: f64) -> Vec<Bow> {
    let em = r.size;
    let (u0, u1) = (r.x0 - more * em, r.x1 + more * em);
    let rise = ((most - 1.8) / 2.0).max(0.5) * em;
    let low = r.y.min(r.low) - rise;
    let high = (r.y + 0.8 * em).max(r.high) + rise;
    let strokes = strokes_in(ground, r, r.area(u0, u1, low, high), most);
    let shapes = joined(strokes, em).into_iter();
    shapes
        .filter_map(|shape| bow(&shape, em, most))
        .filter(|b| b.x1 > u0 && b.x0 < u1 && free(ground, r, b))
        .collect()
}

/// Finds the brackets around the numbers before their signs are read: a line of a bracket is no part of a sign.
pub fn set_aside<'a>(runs: impl Iterator<Item = &'a Run>, ground: &Ground) -> HashSet<Shape> {
    runs.filter(|r| r.has_digit())
        .flat_map(|r| bows_in(ground, r, 2.8, USUAL))
        .flat_map(|b| b.own)
        .filter_map(|own| match own {
            Own::Drawn(shape) => Some(shape),
            Own::Filled => None,
        })
        .collect()
}

fn alike(a: &Bow, b: &Bow, em: f64) -> bool {
    (a.y0 - b.y0).abs() < 0.2 * em && (a.y1 - b.y1).abs() < 0.2 * em
}

/// Do two brackets of the same height, higher than those of one number, stand around this one?
fn is_in_high(r: &Run, ground: &Ground) -> bool {
    let em = r.size;
    let row = r.y + 0.4 * em;
    let mut all = bows_in(ground, r, 2.8, HIGHEST);
    all.retain(|b| b.y0 < row && b.y1 > row);
    let is_right = |b: &Bow| b.side > 0 && b.x0 > r.x1 - 0.5 * em;
    let mut left = all.iter().filter(|a| a.side < 0 && a.x1 < r.x0 + 0.5 * em);
    left.any(|a| all.iter().any(|b| is_right(b) && alike(a, b, em)))
}

pub fn ring(r: &Run, ground: &Ground) -> Option<Bracket> {
    if !r.has_digit() {
        return None;
    }
    let em = r.size;
    let level = |b: &Bow, [low, high]: [f64; 2]| {
        ((b.y0 + b.y1) / 2.0 - (low + high) / 2.0).abs() < 0.35 * em
    };
    let whole = [r.low, r.high];
    let in_it = |b: &Bow| (b.y0 + b.y1) / 2.0 > r.low && (b.y0 + b.y1) / 2.0 < r.high;
    let mut all = bows_in(ground, r, 1.2, USUAL);
    all.retain(|b| level(b, whole) || (r.stacked && in_it(b)));
    // The width of a letter is only roughly known, and a sign that is drawn has room around it.
    let left = (0..all.len())
        .filter(|i| {
            let b = &all[*i];
            b.side < 0 && b.x1 < r.x0 + 0.5 * em && r.x0 - b.x1 < 0.8 * em
        })
        .max_by(|i, k| all[*i].x1.total_cmp(&all[*k].x1));
    let right = (0..all.len())
        .filter(|i| {
            let b = &all[*i];
            b.side > 0 && b.x0 > r.x1 - 0.5 * em && b.x0 - r.x1 < 0.8 * em
        })
        .min_by(|i, k| all[*i].x0.total_cmp(&all[*k].x0));
    let inside = (0..all.len()).any(|i| {
        let at = (all[i].x0 + all[i].x1) / 2.0;
        Some(i) != left && Some(i) != right && at > r.x0 && at < r.x1
    });
    if let (Some(a), Some(b), false) = (left, right, inside) {
        let (a, b) = (&all[a], &all[b]);
        if alike(a, b, em) && (level(a, whole) || r.row.is_some_and(|row| level(a, row))) {
            return Some(Bracket::Both);
        }
    }
    if left.is_some() || right.is_some() || inside {
        return Some(Bracket::One);
    }
    // Two of the same height that stand farther away, one on each side.
    let mut wide = bows_in(ground, r, 2.8, USUAL);
    wide.retain(|b| level(b, whole));
    let a = wide
        .iter()
        .filter(|b| b.x1 < r.x0)
        .max_by(|b, c| b.x1.total_cmp(&c.x1));
    let b = wide
        .iter()
        .filter(|b| b.x0 > r.x1)
        .min_by(|b, c| b.x0.total_cmp(&c.x0));
    let far = a
        .zip(b)
        .is_some_and(|(a, b)| a.side < 0 && b.side > 0 && alike(a, b, em));
    (far || is_in_high(r, ground)).then_some(Bracket::Far)
}
