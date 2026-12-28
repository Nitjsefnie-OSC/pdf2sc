//! The symbol for the projection on a sheet (#201): a cone without its tip, seen from the side, and beside it the two circles
//! that it has from one end.
//! Provenance: original code; plane geometry. Both circles are drawn as seen, so the eye stands at the narrow end, because
//! from the wide one nobody sees the small circle. When the circles stand on the side of the narrow end, a view stands on the
//! side that it is seen from, and that is the third angle. When they stand on the other side it is the first.

use crate::Page;
use crate::shapes::{Point, distance};

/// Points: the larger circle of a symbol is no smaller and no larger.
const RADII: [f64; 2] = [2.0, 60.0];
/// The cone is no farther away and no longer than so many radii of the larger circle.
const FAR: f64 = 12.0;
/// A share: symbols are often drawn by hand, with a cone that is so much wider or narrower than its circles.
const WIDE: f64 = 0.13;
/// So much of a circle, in radians, is there when it comes in pieces.
const MOST: f64 = 5.0;

struct Circle {
    centre: Point,
    radius: f64,
    sweep: f64,
}

/// The circles that are drawn as seen, also those in pieces.
fn circles(page: &Page) -> Vec<Circle> {
    let mut out: Vec<Circle> = Vec::new();
    for (a, _) in page.arcs.iter().filter(|(_, pen)| pen.dash == "none") {
        if !(0.2 * RADII[0]..RADII[1]).contains(&a.radius) {
            continue;
        }
        let slip = 0.1 + 0.03 * a.radius;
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

/// What one pair of circles and the lines beside them say. `k`: the paper's way from the circles to the cone.
fn beside(page: &Page, centre: Point, radii: [f64; 2], k: usize) -> Vec<&'static str> {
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
            // Both ends on one side of the circles, and a cone that is more than a line.
            let cone = near * far > 0.0 && (near - far).abs() > 1.0 && long(n) < 0.95 * long(w);
            if cone && (0..2).all(|s| line(n[s], w[s])) {
                out.push(if near.abs() < far.abs() {
                    "third"
                } else {
                    "first"
                });
            }
        }
    }
    out
}

/// `third` or `first`, when all symbols of the page say the same.
pub fn symbol(page: &Page) -> Option<&'static str> {
    let circles = circles(page);
    let mut said = Vec::new();
    for large in circles.iter().filter(|c| c.radius >= RADII[0]) {
        let within = |c: &&Circle| {
            let share = c.radius / large.radius;
            distance(c.centre, large.centre) < 0.3 + 0.02 * large.radius
                && (0.2..0.9).contains(&share)
        };
        for small in circles.iter().filter(within) {
            for k in 0..2 {
                said.extend(beside(page, large.centre, [small.radius, large.radius], k));
            }
        }
    }
    let first = said.first().copied()?;
    said.iter().all(|s| *s == first).then_some(first)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::page::Pen;
    use crate::shapes::Arc;
    use std::f64::consts::{PI, TAU};

    /// A symbol with its circles at `at`, and a cone whose narrow and wide end are so far away along the paper's `k`.
    fn drawn(page: &mut Page, at: Point, k: usize, [narrow, wide]: [f64; 2], dash: &'static str) {
        let pen = |dash| Pen { width: 0.5, dash };
        for (radius, dash) in [(4.0, dash), (8.0, "none")] {
            let arc = Arc {
                centre: at,
                radius,
                from: 0.0,
                sweep: TAU,
                off: 0.0,
            };
            page.arcs.push((arc, pen(dash)));
        }
        let corner = |along: f64, across: f64| {
            let mut out = [at[0] + across, at[1] + across];
            out[k] = at[k] + along;
            out
        };
        let all = [
            corner(narrow, -4.0),
            corner(wide, -8.0),
            corner(wide, 8.0),
            corner(narrow, 4.0),
        ];
        for i in 0..4 {
            page.lines
                .push(([all[i], all[(i + 1) % 4]], Some(pen("none"))));
        }
    }

    fn page(all: &[(usize, [f64; 2])]) -> Page {
        let mut page = Page::default();
        for (i, (k, cone)) in all.iter().enumerate() {
            let at = [200.0, 200.0 * (i + 1) as f64];
            drawn(&mut page, at, *k, *cone, "none");
        }
        page
    }

    #[test]
    fn the_circles_stand_at_the_end_that_they_are_seen_from_or_at_the_other() {
        for (k, cone, says) in [
            (0, [16.0, 36.0], "third"),
            (0, [-16.0, -36.0], "third"),
            (0, [36.0, 16.0], "first"),
            (0, [-36.0, -16.0], "first"),
            (1, [16.0, 36.0], "third"),
            (1, [36.0, 16.0], "first"),
        ] {
            assert_eq!(symbol(&page(&[(k, cone)])), Some(says), "{k} {cone:?}");
        }
    }

    #[test]
    fn a_word_that_says_the_other_way_leaves_it_open() {
        let mut page = page(&[(0, [16.0, 36.0])]);
        assert_eq!(page.projection(), Some("third"));
        for (said, says) in [
            ("THIRD ANGLE PROJECTION", Some("third")),
            ("FIRST ANGLE PROJECTION", None),
        ] {
            page.texts = vec![crate::Text {
                text: said.into(),
                at: [0.0; 2],
                along: [1.0, 0.0],
                width: 90.0,
                height: 8.0,
                unsure: false,
                parts: Vec::new(),
            }];
            assert_eq!(page.projection(), says, "{said}");
        }
    }

    #[test]
    fn what_is_not_clear_says_nothing() {
        // Both symbols, as in a list of what they mean.
        let both = page(&[(0, [16.0, 36.0]), (0, [36.0, 16.0])]);
        assert_eq!(symbol(&both), None);
        // A circle that is hidden: the eye stands at the wide end.
        let mut hidden = Page::default();
        drawn(&mut hidden, [200.0, 200.0], 0, [16.0, 36.0], "dash");
        assert_eq!(symbol(&hidden), None);
        // Half a circle is none, and two halves are one.
        let half = |page: &mut Page| page.arcs.iter_mut().for_each(|a| a.0.sweep = PI);
        let mut halves = page(&[(0, [16.0, 36.0])]);
        half(&mut halves);
        assert_eq!(symbol(&halves), None);
        halves.arcs.extend(halves.arcs.clone());
        assert_eq!(symbol(&halves), Some("third"));
        // A cone that lacks a side, and one around its own circles.
        let mut open = page(&[(0, [16.0, 36.0])]);
        open.lines.remove(0);
        assert_eq!(symbol(&open), None);
        assert_eq!(symbol(&page(&[(0, [-16.0, 36.0])])), None);
    }
}
