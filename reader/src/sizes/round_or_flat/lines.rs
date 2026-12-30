//! Which lines belong to dimensions and leaders and to no part, and how far the view goes that a line belongs to.
//! Provenance: original code; plane geometry.

use super::super::arrows::{Arrows, far_end};
use super::super::geometry::{Area, around, box_of, cross, grown, minus, to_segment, unit};
use super::super::ground::{Ground, Ink, Shape};
use crate::shapes::{Point, distance};
use std::collections::{HashMap, HashSet};

/// Points: so far an extension line goes on behind the arrow.
const BEHIND: f64 = 14.0;
/// Points: the piece of an extension line on the edge.
const SHORT: f64 = 15.0;
/// Points: lines of one view touch each other.
const TOUCH: f64 = 0.8;
/// Lines and arcs of one view. A larger one is not followed to its end.
const MOST: usize = 4000;

/// Does another line begin, end or go through at this end of a line?
fn is_corner(ground: &Ground, line: usize, end: Point) -> bool {
    let [a, b] = ground.lines[line].ends;
    let own = unit(minus(b, a));
    ground
        .lines_in(around(end, TOUCH))
        .into_iter()
        .any(|(i, [c, d])| {
            i != line
                && distance(c, d) > 2.0
                && cross(own, unit(minus(d, c))).abs() > 0.1
                && to_segment(end, c, d) < TOUCH
        })
}

/// The dimension lines and leaders, which run through an arrow along it, the heads of open arrows, and the extension lines: these
/// end freely a little behind an arrow that points across them.
pub fn aside(ground: &Ground, arrows: &Arrows) -> HashSet<usize> {
    let mut out = HashSet::new();
    let mut across = Vec::new();
    for a in &arrows.all {
        for (i, line) in ground.lines_in(around(a.tip, 1.0)) {
            let [p, q] = line;
            let long = distance(p, q);
            if long < 0.3 || to_segment(a.tip, p, q) > 1.0 {
                continue;
            }
            let slant = cross(a.way, unit(minus(q, p))).abs();
            let head =
                long < 1.3 * a.long.max(4.0) && line.iter().any(|e| distance(*e, a.tip) < 0.5);
            if slant < 0.03 || (head && slant < 0.8) {
                out.insert(i);
            } else if slant > 0.5 {
                let near = if distance(p, a.tip) < distance(q, a.tip) {
                    p
                } else {
                    q
                };
                if distance(near, a.tip) < BEHIND {
                    across.push((i, near, a.tip));
                }
            }
        }
    }
    for (i, end, tip) in across {
        if distance(end, tip) < 1.0 || !is_corner(ground, i, end) {
            out.insert(i);
            out.extend(rest_of(ground, i, far_end(ground.lines[i].ends, tip)));
        }
    }
    out
}

/// The short piece with which an extension line begins on the edge itself, when it is drawn as two.
fn rest_of(ground: &Ground, line: usize, end: Point) -> Option<usize> {
    let [a, b] = ground.lines[line].ends;
    let own = unit(minus(b, a));
    let near = ground.lines_in(around(end, TOUCH)).into_iter();
    near.filter(|(i, l)| {
        *i != line
            && distance(l[0], l[1]) < SHORT
            && cross(own, unit(minus(l[1], l[0]))).abs() < 0.02
            && to_segment(end, l[0], l[1]) < TOUCH
            && !l.iter().any(|e| is_corner(ground, *i, *e))
    })
    .map(|(i, _)| i)
    .next()
}

fn crosses([a, b]: [Point; 2], [c, d]: [Point; 2]) -> bool {
    let side = |p: Point, q: Point, r: Point| cross(minus(q, p), minus(r, p));
    side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0
}

fn touch(ground: &Ground, a: Shape, b: Shape) -> bool {
    match (a, b) {
        (Shape::Line(i), Shape::Line(k)) => {
            let (l, m) = (ground.lines[i].ends, ground.lines[k].ends);
            let near = |p: &Point, [c, d]: [Point; 2]| to_segment(*p, c, d) < TOUCH;
            l.iter().any(|p| near(p, m)) || m.iter().any(|p| near(p, l)) || crosses(l, m)
        }
        (Shape::Line(i), Shape::Arc(k)) | (Shape::Arc(k), Shape::Line(i)) => {
            let (l, arc) = (ground.lines[i].ends, &ground.arcs[k]);
            let on = |p: &Point| (distance(*p, arc.centre) - arc.radius).abs() < TOUCH;
            let ends =
                arc.sweep < 6.2 && arc.ends.iter().any(|p| to_segment(*p, l[0], l[1]) < TOUCH);
            ends || l.iter().any(on)
        }
        (Shape::Arc(i), Shape::Arc(k)) => {
            let (a, b) = (&ground.arcs[i], &ground.arcs[k]);
            a.sweep < 6.2
                && a.ends
                    .iter()
                    .any(|p| b.ends.iter().any(|q| distance(*p, *q) < TOUCH))
        }
    }
}

/// The box around all that hangs together with these lines, without dashed lines and centre lines. A centre line can be drawn as one
/// thin line, or as long and short ones: these end freely on both sides.
pub fn view_of(ground: &Ground, aside: &HashSet<usize>, from: &[usize]) -> Area {
    let mut seen: HashSet<Shape> = from.iter().map(|i| Shape::Line(*i)).collect();
    let mut open: Vec<Shape> = seen.iter().copied().collect();
    let mut out: Option<Area> = None;
    let box_at = |s: Shape| match s {
        Shape::Line(i) => box_of(&ground.lines[i].ends),
        Shape::Arc(i) if ground.arcs[i].sweep > 6.2 => {
            around(ground.arcs[i].centre, ground.arcs[i].radius)
        }
        Shape::Arc(i) => box_of(&ground.arcs[i].points(8)),
    };
    let most = 0.8 * ground.width.min(ground.height);
    // Whether a line is one of a view says nothing about its neighbour, so each is looked at once.
    let mut is_edge: HashMap<usize, bool> = HashMap::new();
    let mut is_part = |next: Shape| match next {
        Shape::Line(i) => *is_edge.entry(i).or_insert_with(|| {
            let l = &ground.lines[i];
            l.ink == Ink::Full
                && !aside.contains(&i)
                && distance(l.ends[0], l.ends[1]) < most
                && l.ends.iter().any(|e| is_corner(ground, i, *e))
        }),
        Shape::Arc(i) => !ground.arcs[i].dash,
    };
    while let Some(s) = open.pop() {
        let b = box_at(s);
        out = Some(out.map_or(b, |o| {
            [
                o[0].min(b[0]),
                o[1].min(b[1]),
                o[2].max(b[2]),
                o[3].max(b[3]),
            ]
        }));
        if seen.len() > MOST {
            break;
        }
        for next in ground.near.within(grown(b, TOUCH)) {
            if !seen.contains(&next) && touch(ground, s, next) && is_part(next) {
                seen.insert(next);
                open.push(next);
            }
        }
    }
    out.unwrap_or([0.0; 4])
}
