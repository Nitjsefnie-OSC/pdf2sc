//! Circles for an inspection whose digits are drawn as lines (#366). Nobody reads the digits here. That they are digits is seen by this:
//! each stands beside a size, there are three or more, and no two have the same strokes in them, as the heads of screws, marked holes or
//! the same letter at two sizes would. One or two stay on the page, and their sizes ask: a letter in a circle, as M or L, changes what
//! its size means. Three different letters look the same as three numbers, so who builds a part marks it.
//! Provenance: original code.

use super::geometry::{around, box_of, grown, holds, middle};
use super::ground::{Ground, Shape};
use super::inspection::{Found, Ring, is_free};
use super::run::Run;
use crate::shapes::{Point, distance};
use std::collections::{HashMap, HashSet};

/// By the size of the letters beside it: how large such a circle is, and how far away it stands.
const WIDE: std::ops::RangeInclusive<f64> = 0.4..=1.3;
const AWAY: f64 = 1.2;
/// Fewer can be letters with a meaning.
const LEAST: usize = 3;
/// Strokes of two digits.
const MOST: usize = 60;
/// More circles than an inspection has numbers of two digits.
const MOST_SIGNS: usize = 99;
/// By the radius: ends of strokes that are so near to each other are one place.
const NEAR: f64 = 0.08;

/// The ends of the strokes in a circle, from their middle.
type Form = Vec<Point>;

struct Sign {
    ring: Ring,
    form: Form,
    /// The directions of the sizes beside it.
    along: Vec<Point>,
}

/// What is drawn in this circle, when it can be one or two digits.
fn inner(ground: &Ground, ring: &Ring) -> Option<(HashSet<Shape>, Form)> {
    let (c, r) = (ring.centre, ring.radius);
    let (mut own, mut points): (HashSet<Shape>, Vec<Point>) = (HashSet::new(), Vec::new());
    for shape in ground.near.within(around(c, 0.7 * r)) {
        let its = match shape {
            Shape::Line(i) => ground.lines[i].ends.to_vec(),
            Shape::Arc(i) => ground.arcs[i].points(4),
        };
        if its.iter().all(|p| distance(*p, c) < 0.95 * r) {
            own.insert(shape);
            points.extend(its);
        }
    }
    if points.is_empty() || own.len() > MOST {
        return None;
    }
    let b = box_of(&points);
    let long = (b[2] - b[0]).max(b[3] - b[1]);
    let at = middle([b[0], b[1]], [b[2], b[3]]);
    if !(0.7 * r..=1.7 * r).contains(&long) || distance(at, c) > 0.35 * r {
        return None;
    }
    let form = points.iter().map(|p| [p[0] - at[0], p[1] - at[1]]);
    Some((own, form.collect()))
}

/// As it stands in the direction of this text, and with the circle as large as 1 when `by` is its radius.
fn turned(form: &Form, [cos, sin]: Point, by: f64) -> Form {
    let one = |[x, y]: &Point| [(x * cos + y * sin) / by, (y * cos - x * sin) / by];
    form.iter().map(one).collect()
}

fn is_same(a: &Form, b: &Form, near: f64) -> bool {
    let all_in = |a: &Form, b: &Form| a.iter().all(|p| b.iter().any(|q| distance(*p, *q) < near));
    all_in(a, b) && all_in(b, a)
}

/// Do they have the same strokes in them: as they lie on the page or each as its size does, and as large as each other or each as large
/// as its circle?
fn are_alike(a: &Sign, b: &Sign) -> bool {
    let near = NEAR * a.ring.radius.min(b.ring.radius);
    let level = [[1.0, 0.0]; 2];
    let own = |a: &Sign, b: &Sign| -> Vec<[Point; 2]> {
        let all = a.along.iter();
        all.flat_map(|u| b.along.iter().map(|v| [*u, *v])).collect()
    };
    let mut ways = own(a, b);
    ways.push(level);
    ways.into_iter().any(|[u, v]| {
        let as_large = is_same(&turned(&a.form, u, 1.0), &turned(&b.form, v, 1.0), near);
        let [p, q] = [(a, u), (b, v)].map(|(s, way)| turned(&s.form, way, s.ring.radius));
        as_large || is_same(&p, &q, NEAR)
    })
}

/// `sizes`: the texts with a digit that are no such number themselves.
pub fn drawn_numbers(ground: &Ground, sizes: &[Run]) -> Vec<Found> {
    let mut seen: HashMap<usize, Option<usize>> = HashMap::new();
    let mut all: Vec<Sign> = Vec::new();
    for r in sizes {
        let reach = grown(box_of(&r.corners(0.0)), AWAY * r.size);
        for (i, a) in ground.arcs_in(reach) {
            let is_round = a.sweep > 6.0 && WIDE.contains(&(a.radius / r.size));
            if !is_round || !holds(reach, a.centre, a.radius) {
                continue;
            }
            let its = *seen.entry(i).or_insert_with(|| {
                let ring = Ring {
                    centre: a.centre,
                    radius: a.radius,
                    own: HashSet::from([Shape::Arc(i)]),
                };
                let (own, form) = inner(ground, &ring)?;
                is_free(ground, &ring, &own).then(|| {
                    let own = ring.own.union(&own).copied().collect();
                    all.push(Sign {
                        ring: Ring { own, ..ring },
                        form,
                        along: Vec::new(),
                    });
                    all.len() - 1
                })
            });
            if let Some(sign) = its.map(|k| &mut all[k])
                && !sign.along.contains(&r.along)
            {
                sign.along.push(r.along);
            }
        }
    }
    let differ = || (0..all.len()).all(|i| all[..i].iter().all(|o| !are_alike(o, &all[i])));
    if (LEAST..=MOST_SIGNS).contains(&all.len()) && differ() {
        all.into_iter().map(|s| Found::drawn(s.ring)).collect()
    } else {
        Vec::new()
    }
}
