//! The numbers in circles that an inspector puts beside the sizes (#366), found by their form before any text is put together: one or
//! two digits in the middle of a small closed circle, with no line through it or away from it, most of them beside a size, and none
//! twice. The page is then read as if they were not there. What is only nearly so stays on the page, and the later steps ask.
//! Provenance: original code; that each size of a sheet gets a number in a circle for its inspection is common practice.

use super::balloons::is_number;
use super::boxes::ring_of;
use super::drawn_numbers::drawn_numbers;
use super::geometry::{around, box_of, cross, dot, minus, to_segment};
use super::ground::{Ground, Shape};
use super::inspected::Numbered;
use super::level::wide;
use super::own;
use super::run::{Run, run};
use crate::Text;
use crate::shapes::{Point, distance};
use std::collections::HashSet;

/// By the size of the letters: how far the middle of the circle is from that of its number, how large the circle is at most, and how
/// far a size is from the circle beside it.
const OFF: f64 = 0.3;
const MOST: f64 = 1.3;
pub(super) const BESIDE: f64 = 1.2;
/// Two arcs of one circle are so equal, as a share. A circle of the same sheet is up to so many times as large as another one around
/// as many digits: some are as wide as their digits, and a 1 is narrow.
pub(super) const ALIKE: f64 = 0.1;
const LARGEST: f64 = 1.25;
/// By the radius: so near to the middle no other line goes, and so far away the rules of a cell are.
const CLEAR: f64 = 0.7;
const CELL: f64 = 4.0;
/// Strokes near one number: more are no circle.
const STROKES: usize = 400;

#[derive(Clone)]
pub(super) struct Ring {
    pub centre: Point,
    pub radius: f64,
    pub own: HashSet<Shape>,
}

/// Where in its text the number stands.
#[derive(Clone, Copy, PartialEq)]
enum End {
    Whole,
    First,
    Last,
}

pub(super) struct Found {
    /// The text of the ground with the number, and where in it.
    text: Option<(usize, End)>,
    number: String,
    ring: Ring,
}

impl Found {
    pub fn drawn(ring: Ring) -> Self {
        Self {
            text: None,
            number: String::new(),
            ring,
        }
    }
}

/// The least radius of a circle that goes around these digits.
pub(super) fn tight(r: &Run) -> f64 {
    0.95 * ((r.x1 - r.x0) / 2.0).hypot(0.35 * r.size)
}

/// The closed circle around this run, however it is drawn.
pub(super) fn ring_at(ground: &Ground, r: &Run) -> Option<Ring> {
    let (at, em) = (r.corner((r.x0 + r.x1) / 2.0, r.y + 0.35 * r.size), r.size);
    let sizes = tight(r)..=(MOST * em).max(1.3 * tight(r));
    let is_here = |c: Point, radius: f64| distance(c, at) < OFF * em && sizes.contains(&radius);
    let mut arcs = ground.arcs_in(around(at, 0.5));
    arcs.retain(|(_, a)| is_here(a.centre, a.radius));
    arcs.sort_by(|a, b| a.1.radius.total_cmp(&b.1.radius));
    for (_, first) in &arcs {
        let near = ALIKE * first.radius;
        let same = arcs.iter().filter(|(_, a)| {
            distance(a.centre, first.centre) < near && a.radius - first.radius < near
        });
        let own: Vec<_> = same.filter(|(_, a)| a.radius >= first.radius).collect();
        if own.iter().map(|(_, a)| a.sweep).sum::<f64>() > 6.0 {
            return Some(Ring {
                centre: first.centre,
                radius: first.radius,
                own: own.iter().map(|(i, _)| Shape::Arc(*i)).collect(),
            });
        }
    }
    let (mut strokes, mut of) = (Vec::new(), Vec::new());
    for shape in ground.near.within(around(at, *sizes.end())) {
        match shape {
            Shape::Line(i) => strokes.push(ground.lines[i].ends),
            Shape::Arc(i) if ground.arcs[i].radius <= *sizes.end() => {
                let points = ground.arcs[i].points(8);
                strokes.extend(points.windows(2).map(|p| [p[0], p[1]]));
            }
            Shape::Arc(_) => {}
        }
        of.resize(strokes.len(), shape);
    }
    let found = (strokes.len() < STROKES).then(|| ring_of(&strokes, sizes.end() / 0.65))??;
    is_here(found.centre, found.radius).then(|| Ring {
        centre: found.centre,
        radius: found.radius,
        own: found.own.into_iter().map(|i| of[i]).collect(),
    })
}

/// One or two digits alone in a circle: no text beside them belongs to them.
pub(super) fn is_ringed(ground: &Ground, r: &Run) -> bool {
    r.text.len() <= 2 && is_number(&r.text) && ring_at(ground, r).is_some()
}

/// Is there a level rule on both sides of the circle and an upright one too, as around the number in a row of a list?
fn in_cell(ground: &Ground, ring: &Ring) -> bool {
    let (c, r) = (ring.centre, ring.radius);
    let lines = ground.lines_in(around(c, CELL * r));
    (0..2).all(|k| {
        let side = |way: f64| {
            lines.iter().any(|(i, [a, b])| {
                let away = way * (a[k] - c[k]);
                let ends = [a[1 - k].min(b[1 - k]), a[1 - k].max(b[1 - k])];
                !ring.own.contains(&Shape::Line(*i))
                    && (a[k] - b[k]).abs() < 0.3
                    && away > 0.9 * r
                    && away < CELL * r
                    && ends[0] < c[1 - k] - 0.9 * r
                    && ends[1] > c[1 - k] + 0.9 * r
            })
        };
        side(-1.0) && side(1.0)
    })
}

/// Does nothing go through the circle or away from it, and none go around it? A hole has its centre lines, or a second circle around
/// it, and the number of a part has a line to that part. `inner`: what is drawn in it and belongs to it.
pub(super) fn is_free(ground: &Ground, ring: &Ring, inner: &HashSet<Shape>) -> bool {
    let (c, r) = (ring.centre, ring.radius);
    let is_other = |s: &Shape| !ring.own.contains(s) && !inner.contains(s);
    let near = ground.near.within(around(c, r + 1.0));
    let clear = near.into_iter().filter(is_other).all(|s| match s {
        Shape::Line(i) => {
            let [a, b] = ground.lines[i].ends;
            let leads = [(a, b), (b, a)].into_iter().any(|(p, q)| {
                let way = minus(q, p);
                let past = cross(way, minus(c, p)).abs() / dot(way, way).sqrt().max(1e-9);
                (distance(p, c) - r).abs() < 0.15 * r + 0.4
                    && distance(q, c) > 1.6 * r
                    && past < 0.35 * r
            });
            to_segment(c, a, b) > CLEAR * r && !leads
        }
        Shape::Arc(i) => {
            let a = &ground.arcs[i];
            let around_it = distance(a.centre, c) < 0.2 * r && a.radius < 5.0 * r;
            let far = |p: Point| distance(p, c) > CLEAR * r;
            !around_it && a.points(24).into_iter().all(far)
        }
    });
    clear && !in_cell(ground, ring)
}

/// The number at one end of a text that the file gives as one with the size beside it: 3.5 7.
fn at_end(r: &Run, end: End) -> Option<Run> {
    let (first, last) = (r.text.split_once(' ')?, r.text.rsplit_once(' ')?);
    let number = if end == End::First { first.0 } else { last.1 };
    if number.len() > 2 || !is_number(number) {
        return None;
    }
    let letters: Vec<char> = r.text.chars().collect();
    let each = ((r.x1 - r.x0) / wide(&letters)).min(1.1 * r.size);
    let long = each * wide(&number.chars().collect::<Vec<_>>());
    let part = match r.pieces.as_slice() {
        [] => None,
        [p, ..] if end == End::First && p.text == number => Some([p.x0, p.x1]),
        [.., p] if end == End::Last && p.text == number => Some([p.x0, p.x1]),
        _ => return None,
    };
    let [x0, x1] = part.unwrap_or(match end {
        End::First => [r.x0, r.x0 + long],
        _ => [r.x1 - long, r.x1],
    });
    Some(Run {
        text: number.into(),
        x0,
        x1,
        ..r.clone()
    })
}

/// All that have the form.
fn formed(ground: &Ground) -> Vec<Found> {
    let mut out = Vec::new();
    for (i, t) in ground.texts.iter().enumerate() {
        let r = run(t, i);
        for end in [End::Whole, End::First, End::Last] {
            let number = match end {
                End::Whole => (r.text.len() <= 2 && is_number(&r.text)).then(|| r.clone()),
                _ => at_end(&r, end),
            };
            let Some(number) = number else { continue };
            let ring = ring_at(ground, &number);
            if let Some(ring) = ring.filter(|ring| is_free(ground, ring, &HashSet::new())) {
                out.push(Found {
                    text: Some((i, end)),
                    number: number.text,
                    ring,
                });
            }
        }
    }
    out
}

/// How far the edge of the circle is from this box around a text.
pub(super) fn gap(ring: &Ring, corners: &[Point; 4]) -> f64 {
    let ([x, y], b) = (ring.centre, box_of(corners));
    let across = (b[0] - x).max(x - b[2]).max(0.0);
    across.hypot((b[1] - y).max(y - b[3]).max(0.0)) - ring.radius
}

/// The numbers of an inspection, when the form of the sheet is that of one.
pub(super) fn found(ground: &Ground) -> Vec<Found> {
    let mut all = formed(ground);
    let whole: HashSet<usize> = all
        .iter()
        .filter_map(|f| f.text.filter(|t| t.1 == End::Whole))
        .map(|t| t.0)
        .collect();
    let texts = ground.texts.iter().enumerate();
    let sizes: Vec<Run> = texts
        .filter(|(i, _)| !whole.contains(i))
        .map(|(i, t)| run(t, i))
        .filter(Run::has_digit)
        .collect();
    all.extend(drawn_numbers(ground, &sizes));
    let mut seen = HashSet::new();
    let once = all
        .iter()
        .all(|f| f.number.is_empty() || seen.insert(f.number.clone()));
    let alike = (0..3).all(|long| {
        let own = all.iter().filter(|f| f.number.len() == long);
        let radii: Vec<f64> = own.map(|f| f.ring.radius).collect();
        let least = radii.iter().copied().fold(f64::INFINITY, f64::min);
        radii.iter().all(|r| *r <= LARGEST * least)
    });
    let at_size = |f: &&Found| {
        f.text.is_some_and(|t| t.1 != End::Whole)
            || (sizes.iter()).any(|r| gap(&f.ring, &r.corners(0.0)) < BESIDE * r.size)
    };
    let beside = all.iter().filter(at_size).count();
    if once && alike && 2 * beside > all.len() {
        all
    } else {
        Vec::new()
    }
}

/// Do these numbers mean something else that the sheet names: its notes, or the parts of a list? `runs`: the texts without them.
pub(super) fn is_named(found: &[Found], runs: &[Run]) -> bool {
    let numbers: Vec<usize> = found.iter().filter_map(|f| f.number.parse().ok()).collect();
    own::are_of_notes(runs, &numbers) || super::assembly::listed(runs) > 1
}

/// The text without the number at this end of it.
fn cut(t: &Text, end: End, ring: &Ring) -> Text {
    let text = t.text.trim();
    let r = run(t, 0);
    let mut out = t.clone();
    let at = r.local(ring.centre)[0];
    if end == End::First {
        let from = (at + ring.radius).min(r.x1) - r.x0;
        out.text = text.split_once(' ').map_or(text, |s| s.1).into();
        out.at = [0, 1].map(|k| t.at[k] + from * t.along[k]);
        out.width = t.width - from;
        out.parts = t.parts.iter().skip(1).cloned().collect();
        for part in &mut out.parts {
            (part.from, part.to) = (part.from - from, part.to - from);
        }
    } else {
        out.text = text.rsplit_once(' ').map_or(text, |s| s.0).into();
        out.width = (at - ring.radius - r.x0).max(0.0);
        out.parts.pop();
    }
    if out.parts.len() < 2 {
        out.parts.clear();
    }
    out
}

/// Takes them from the ground, with their circles.
pub(super) fn take(found: &[Found], ground: &mut Ground) -> Vec<Numbered> {
    let (mut texts, mut shapes) = (HashSet::new(), HashSet::new());
    for f in found {
        shapes.extend(f.ring.own.iter().copied());
        match f.text {
            Some((i, End::Whole)) => {
                texts.insert(i);
            }
            Some((i, end)) => ground.texts[i] = cut(&ground.texts[i], end, &f.ring),
            None => {}
        }
    }
    ground.leave_out(&texts, &shapes);
    let numbered = found.iter().map(|f| Numbered {
        number: f.number.clone(),
        centre: f.ring.centre,
        radius: f.ring.radius,
        beside: None,
        outside: false,
    });
    numbered.collect()
}
