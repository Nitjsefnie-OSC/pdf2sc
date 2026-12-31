//! The symbol for the projection on a sheet (#201): a cone without its tip, seen from the side, and beside it the two circles
//! that it has from one end.
//! Provenance: original code; plane geometry. Both circles are drawn as seen, so the eye stands at the narrow end, because
//! from the wide one nobody sees the small circle. When the circles stand on the side of the narrow end, a view stands on the
//! side that it is seen from, and that is the third angle. When they stand on the other side it is the first.
//!
//! A hole with a chamfer or a countersink has the same circles, and its section the same cone, but there the eye looks into
//! the wide end: read as a symbol it says the wrong way. So `symbol_alone` asks for all that sets a symbol apart from the views
//! of a part, and what is not sure is no symbol.

use super::symbol_alone::Shape;
use crate::Page;
use crate::shapes::{Point, distance};

/// Points: the larger circle of a symbol is no smaller and no larger.
const RADII: [f64; 2] = [2.0, 30.0];
/// The cone is no farther away and no longer than so many radii of the larger circle.
const FAR: f64 = 12.0;
/// A share: symbols are often drawn by hand, with a cone that is so much wider or narrower than its circles.
const WIDE: f64 = 0.13;
/// So much of a circle, in radians, is there when it comes in pieces.
pub(super) const MOST: f64 = 5.0;
/// The cone is so many times as long as each of its sides comes in. For a chamfer of 45 degrees this is 1, for a countersink
/// of 60 degrees 1.73, and for a wider one less.
const SLENDER: f64 = 2.0;

struct Circle {
    centre: Point,
    radius: f64,
    sweep: f64,
}

/// Two circles, or two of their middles, are one when they are nearer than this.
pub(super) fn slip(radius: f64) -> f64 {
    0.1 + 0.03 * radius
}

/// The circles that are drawn as seen, also those in pieces.
fn circles(page: &Page) -> Vec<Circle> {
    let mut out: Vec<Circle> = Vec::new();
    for (a, _) in page.arcs.iter().filter(|(_, pen)| pen.dash == "none") {
        if !(0.2 * RADII[0]..RADII[1]).contains(&a.radius) {
            continue;
        }
        let slip = slip(a.radius);
        let same = |c: &&mut Circle| {
            distance(c.centre, a.centre) < slip && (c.radius - a.radius).abs() < slip
        };
        match out.iter_mut().find(same) {
            Some(known) => known.sweep += a.sweep,
            None => out.push(Circle {
                centre: a.centre,
                radius: a.radius,
                sweep: a.sweep,
            }),
        }
    }
    out.retain(|c| c.sweep > MOST);
    out
}

/// The cones beside one pair of circles. `k`: the paper's way from the circles to the cone.
fn beside(page: &Page, centre: Point, radii: [f64; 2], k: usize) -> Vec<Shape> {
    let long = |[p, q]: &[Point; 2]| (p[1 - k] - q[1 - k]).abs();
    // The two ends of the cone stand across the way, with their middles on it, and are as wide as the circles.
    let ends = |radius: f64| -> Vec<[Point; 2]> {
        let its = page.lines.iter().map(|(line, _)| line).filter(|line| {
            let [p, q] = line;
            let away = (p[k] - centre[k]).abs();
            let middle = (p[1 - k] + q[1 - k]) / 2.0;
            (p[k] - q[k]).abs() < 0.3
                && (middle - centre[1 - k]).abs() < 0.3 + 0.05 * radii[1]
                && (long(line) - 2.0 * radius).abs() < 0.3 + WIDE * 2.0 * radius
                && (radii[1]..FAR * radii[1]).contains(&away)
        });
        let up = |[p, q]: &[Point; 2]| {
            if p[1 - k] < q[1 - k] {
                [*p, *q]
            } else {
                [*q, *p]
            }
        };
        its.map(up).collect()
    };
    let line = |a: Point, b: Point| {
        let is = |p: Point, q: Point| distance(p, a) < 0.3 && distance(q, b) < 0.3;
        let mut all = page.lines.iter();
        all.any(|([p, q], _)| is(*p, *q) || is(*q, *p))
    };
    let (narrow, wide) = (ends(radii[0]), ends(radii[1]));
    let mut out = Vec::new();
    for n in &narrow {
        for w in &wide {
            let [near, far] = [n, w].map(|end| end[0][k] - centre[k]);
            let length = (near - far).abs();
            // Both ends on one side of the circles, and a cone that is more than a line.
            let cone = near * far > 0.0 && length > 1.0 && long(n) < 0.95 * long(w);
            let slender = length > SLENDER * (long(w) - long(n)) / 2.0;
            if cone && slender && (0..2).all(|s| line(n[s], w[s])) {
                out.push(Shape {
                    centre,
                    radii,
                    k,
                    ends: [*n, *w],
                });
            }
        }
    }
    out
}

/// All symbols of the page.
pub(super) fn symbols(page: &Page) -> Vec<Shape> {
    let circles = circles(page);
    let mut out = Vec::new();
    for large in circles.iter().filter(|c| c.radius >= RADII[0]) {
        let within = |c: &&Circle| {
            let share = c.radius / large.radius;
            distance(c.centre, large.centre) < 0.3 + 0.02 * large.radius
                && (0.2..0.9).contains(&share)
        };
        for small in circles.iter().filter(within) {
            for k in 0..2 {
                let all = beside(page, large.centre, [small.radius, large.radius], k);
                out.extend(all.into_iter().filter(|s| s.alone(page)));
            }
        }
    }
    out
}

/// `third` or `first`, when all symbols of the page say the same.
pub fn symbol(page: &Page) -> Option<&'static str> {
    let said: Vec<_> = symbols(page).iter().map(Shape::says).collect();
    let first = said.first().copied()?;
    said.iter().all(|s| *s == first).then_some(first)
}

#[cfg(test)]
#[path = "symbol_tests.rs"]
mod tests;
