//! Round ends of dimension lines: a filled dot (#201, #558) and an open circle (#559). A small round counts only as the end of a line
//! that aims at its middle and stops there or at its rim, and only where something else goes through that middle. For a dot this is an
//! extension line, an edge, or the round edge of a hole. An open circle can be a small hole too, so it is an end only when nothing says
//! that it is one (#596): only an extension line goes through it, and in doubt it is no end.
//! Provenance: original code; the forms are common practice on drawings.

use super::arrows::{Arrow, ends_of, far_end, heads_of};
use super::ends::is_crossed;
use super::geometry::{around, box_of, cross, dot, middle, minus, to_segment, unit};
use super::ground::{Ground, Shape};
use super::leaders::{Circle, circles_of};
use super::near::Near;
use crate::shapes::{Point, distance};
use std::collections::HashSet;
use std::f64::consts::TAU;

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

/// Does a larger round go through the middle? `way`: only the edge of something, and only across this line.
fn is_on_round(ground: &Ground, round: &Small, way: Option<Point>) -> bool {
    let here = ground.arcs_in(around(round.centre, 0.6)).into_iter();
    here.into_iter().any(|(_, arc)| {
        let out = minus(round.centre, arc.centre);
        let at = out[1].atan2(out[0]);
        let on = (at - arc.from).rem_euclid(TAU);
        // The round through a row of holes can have a gap at each of them.
        let gap = if way.is_some() {
            0.0
        } else {
            round.wide / arc.radius
        };
        arc.radius > 0.6 * round.wide
            && (distance(round.centre, arc.centre) - arc.radius).abs() < 0.6
            && (on <= arc.sweep + gap || on >= TAU - gap)
            && way.is_none_or(|way| {
                !arc.dash && arc.radius > round.wide && dot(way, unit(out)).abs() > 0.3
            })
    })
}

/// Is an extension line all that goes through this open circle or comes to it, beside the line that it ends? What else does says that
/// it is a hole: a middle line in any direction, which is dashed or goes equally far to both sides, or the line of another size.
fn is_only_extended(ground: &Ground, round: &Small, way: Point) -> bool {
    let (tip, wide) = (round.centre, round.wide);
    let near = 0.5 * wide + 0.3;
    let mut across: Option<Point> = None;
    for (i, [a, b]) in ground.lines_in(around(tip, near)) {
        let u = unit(minus(b, a));
        if to_segment(tip, a, b) > near || cross(u, minus(tip, a)).abs() > 0.1 * wide + 0.1 {
            continue;
        }
        let on = [a, b].map(|p| dot(u, minus(p, tip)));
        let (low, high) = (-on[0].min(on[1]), on[0].max(on[1]));
        let (short, long) = (low.min(high), low.max(high));
        let is_through = short > 0.45 * wide;
        let turn = cross(way, u).abs();
        let is_known = if turn < 0.1 {
            !is_through && long > wide
        } else {
            turn > 0.3
                && is_through
                && short < 0.8 * long
                && !ground.lines[i].dash
                && across.is_none_or(|other| cross(other, u).abs() < 0.1)
        };
        if !is_known {
            return false;
        }
        if turn > 0.3 {
            across = Some(u);
        }
    }
    across.is_some()
}

/// The ends that this round is: one for each of its lines.
fn ends_at(ground: &Ground, ends: &Near<usize>, round: &Small) -> Vec<Arrow> {
    let (tip, wide) = (round.centre, round.wide);
    if round.open && is_on_round(ground, round, None) {
        return Vec::new();
    }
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
            && if round.open {
                is_only_extended(ground, round, way)
            } else {
                is_on_round(ground, round, Some(way)) || is_crossed(ground, tip, way, wide)
            };
        is_end.then_some(Arrow {
            tip,
            way,
            long: wide,
            slash: true,
        })
    })
    .collect()
}

/// Is the tip of an arrow at its rim or in it? Then it is what that arrow points at.
fn is_pointed_at(heads: &Near<usize>, round: &Small) -> bool {
    let near = around(round.centre, 0.5 * round.wide + 0.5);
    !heads.within(near).is_empty()
}

/// A small round at the end of a line, or where two of them meet. `heads`: the tips of all other arrows.
pub fn small_rounds(ground: &Ground, ends: &Near<usize>, heads: &Near<usize>) -> Vec<Arrow> {
    let open = open_circles(ground).filter(|c| !is_pointed_at(heads, c));
    let all = dots(ground).chain(open);
    all.flat_map(|round| ends_at(ground, ends, &round))
        .collect()
}

/// The open circles that end a line: none of them is a part of a sign beside a number.
pub fn no_signs(ground: &Ground) -> HashSet<Shape> {
    let mut circles: Vec<Small> = open_circles(ground).collect();
    if circles.is_empty() {
        return HashSet::new();
    }
    let ends = ends_of(ground);
    circles.retain(|c| !ends_at(ground, &ends, c).is_empty());
    if !circles.is_empty() {
        let heads = heads_of(ground, &ends).tips;
        circles.retain(|c| !is_pointed_at(&heads, c));
    }
    let arcs = circles.into_iter().flat_map(|c| c.arcs);
    arcs.map(Shape::Arc).collect()
}
