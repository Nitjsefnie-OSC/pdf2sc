//! Circles for an inspection whose digits are drawn as lines (#366). Nobody reads the digits here. That they are digits is seen by this:
//! each stands beside a size, there are three or more, and no two have the same strokes in them, as the heads of screws or marked holes
//! would. One or two stay on the page, and their sizes ask: a letter in a circle, as M or L, changes what its size means.
//! Provenance: original code.

use super::geometry::{around, box_of, grown, middle};
use super::ground::{Ground, Shape};
use super::inspection::{Found, Ring, is_free};
use super::run::Run;
use crate::shapes::{Point, distance};
use std::collections::{BTreeSet, HashSet};

/// By the size of the letters beside it: how large such a circle is, and how far away it stands.
const WIDE: std::ops::RangeInclusive<f64> = 0.4..=1.3;
const AWAY: f64 = 1.2;
/// Fewer can be letters with a meaning.
const LEAST: usize = 3;
/// Strokes of two digits.
const MOST: usize = 60;

/// The ends of the strokes in a circle, by its radius and its middle, in steps of a tenth.
type Form = BTreeSet<[i64; 2]>;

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
    let step = |v: f64| (10.0 * v / r).round() as i64;
    let form = points
        .iter()
        .map(|p| [step(p[0] - at[0]), step(p[1] - at[1])]);
    Some((own, form.collect()))
}

/// `sizes`: the texts with a digit that are no such number themselves.
pub fn drawn_numbers(ground: &Ground, sizes: &[Run]) -> Vec<Found> {
    let mut seen = HashSet::new();
    let mut all: Vec<(Ring, Form)> = Vec::new();
    for r in sizes {
        let reach = grown(box_of(&r.corners(0.0)), AWAY * r.size);
        for (i, a) in ground.arcs_in(reach) {
            let near = |p: Point| super::geometry::holds(reach, p, a.radius);
            let is_round = a.sweep > 6.0 && WIDE.contains(&(a.radius / r.size));
            if !is_round || !near(a.centre) || !seen.insert(i) {
                continue;
            }
            let ring = Ring {
                centre: a.centre,
                radius: a.radius,
                own: HashSet::from([Shape::Arc(i)]),
            };
            let Some((own, form)) = inner(ground, &ring) else {
                continue;
            };
            if is_free(ground, &ring, &own) {
                let own = ring.own.union(&own).copied().collect();
                all.push((Ring { own, ..ring }, form));
            }
        }
    }
    let differ = (0..all.len()).all(|i| all[..i].iter().all(|o| o.1 != all[i].1));
    if differ && all.len() >= LEAST {
        all.into_iter().map(|o| Found::drawn(o.0)).collect()
    } else {
        Vec::new()
    }
}
