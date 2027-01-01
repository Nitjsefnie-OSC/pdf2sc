//! Round ends of dimension lines: a filled dot (#201, #558) and an open circle (#559). One rule for both: a small round counts only as
//! the end of a line that aims at its middle and stops there or at its rim, and only where something else goes through that middle: an
//! extension line, an edge, or the round edge of a hole.
//! Provenance: original code; the forms are common practice on drawings.

use super::arrows::{Arrow, ends_of, far_end};
use super::ends::is_crossed;
use super::geometry::{around, box_of, cross, dot, middle, minus, to_segment, unit};
use super::ground::{Ground, Shape};
use super::leaders::{Circle, circles_of};
use super::near::Near;
use crate::shapes::{Point, distance};
use std::collections::HashSet;

/// Points: the smallest and the largest one, from rim to rim.
const WIDE: [f64; 2] = [0.8, 6.0];
/// Radians: an open circle is drawn whole.
const WHOLE: f64 = 6.2;

struct Small {
    centre: Point,
    wide: f64,
    open: bool,
    arcs: Vec<usize>,
}

/// A small filled round.
fn filled(shape: &[Point]) -> Option<Small> {
    let [x0, y0, x1, y1] = box_of(shape);
    let (wide, high) = (x1 - x0, y1 - y0);
    let centre = middle([x0, y0], [x1, y1]);
    let is_round = |p: &Point| (2.0 * distance(*p, centre) / wide - 1.0).abs() < 0.12;
    (shape.len() >= 8
        && (WIDE[0]..=WIDE[1]).contains(&wide)
        && (wide - high).abs() < 0.1 * wide
        && shape.iter().all(is_round))
    .then_some(Small {
        centre,
        wide,
        open: false,
        arcs: Vec::new(),
    })
}

/// A dot of many curves has too many corners to be kept among the filled shapes: it is a blot.
fn dots(ground: &Ground) -> impl Iterator<Item = Small> {
    let shapes = ground.fills.iter().chain(ground.blot_shapes());
    shapes.filter_map(|s| filled(s))
}

fn open_circles(ground: &Ground) -> impl Iterator<Item = Small> {
    let circles = circles_of(ground, &HashSet::new()).into_iter();
    let small =
        |c: &Circle| !c.dash && c.sweep > WHOLE && (WIDE[0]..=WIDE[1]).contains(&(2.0 * c.radius));
    circles.filter(small).map(|c| Small {
        centre: c.centre,
        wide: 2.0 * c.radius,
        open: true,
        arcs: c.arcs,
    })
}

/// Does the round edge of something larger go through the middle, across the line? No small hole has its middle there. It can have it on
/// the round middle line of a row of holes, which is dashed.
fn is_on_round(ground: &Ground, round: &Small, way: Point) -> bool {
    let here = ground.arcs_in(around(round.centre, 0.6)).into_iter();
    here.into_iter().any(|(_, arc)| {
        let out = minus(round.centre, arc.centre);
        let at = out[1].atan2(out[0]);
        let on = (at - arc.from).rem_euclid(std::f64::consts::TAU);
        !arc.dash
            && arc.radius > round.wide
            && (distance(round.centre, arc.centre) - arc.radius).abs() < 0.6
            && on <= arc.sweep
            && dot(way, unit(out)).abs() > 0.3
    })
}

/// A line that goes from rim to rim the same way as the dimension line is the middle line of a small hole.
fn is_hole(ground: &Ground, round: &Small, way: Point) -> bool {
    let here = ground.lines_in(around(round.centre, 0.3)).into_iter();
    here.into_iter().any(|(_, [a, b])| {
        let on = [a, b].map(|p| dot(way, minus(p, round.centre)));
        cross(way, unit(minus(b, a))).abs() < 0.1
            && to_segment(round.centre, a, b) < 0.3
            && on[0].min(on[1]) < -0.45 * round.wide
            && on[0].max(on[1]) > 0.45 * round.wide
    })
}

/// The ends that this round is: one for each of its lines.
fn ends_at(ground: &Ground, ends: &Near<usize>, round: &Small) -> Vec<Arrow> {
    let (tip, wide) = (round.centre, round.wide);
    let all = ends.within(around(tip, 0.6 * wide)).into_iter();
    all.filter_map(|l| {
        let line = ground.lines[l].ends;
        let other = far_end(line, tip);
        let end = far_end(line, other);
        let way = unit(minus(tip, other));
        let aims = cross(unit(minus(end, other)), minus(tip, end)).abs() < 0.1 * wide + 0.1;
        // As much of it as the round is wide stands out. A narrow place has no more.
        let is_long = distance(line[0], line[1]) > if round.open { wide } else { 1.5 * wide };
        let is_end = aims
            && is_long
            && (is_on_round(ground, round, way)
                || is_crossed(ground, tip, way, wide)
                    && !(round.open && is_hole(ground, round, way)));
        is_end.then_some(Arrow {
            tip,
            way,
            long: wide,
            slash: true,
        })
    })
    .collect()
}

/// A small round at the end of a line, or where two of them meet.
pub fn small_rounds(ground: &Ground, ends: &Near<usize>) -> Vec<Arrow> {
    let all = dots(ground).chain(open_circles(ground));
    all.flat_map(|round| ends_at(ground, ends, &round))
        .collect()
}

/// The open circles that end a line: none of them is a part of a sign beside a number.
pub fn no_signs(ground: &Ground) -> HashSet<Shape> {
    let circles: Vec<Small> = open_circles(ground).collect();
    if circles.is_empty() {
        return HashSet::new();
    }
    let ends = ends_of(ground);
    let all = circles.into_iter();
    all.filter(|c| !ends_at(ground, &ends, c).is_empty())
        .flat_map(|c| c.arcs)
        .map(Shape::Arc)
        .collect()
}
