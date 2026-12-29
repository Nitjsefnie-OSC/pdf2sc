//! Square brackets around a number that are drawn as lines and not written as letters: some programs draw those of the second unit so.
//! Provenance: original code (#301). A bracket is known by its shape alone: an upright line with a short level one at each end.

use super::ground::{Ground, Shape};
use super::run::Run;
use super::sign::{Sign, sign_but};
use crate::shapes::{Point, distance};
use std::collections::HashSet;

/// Letters: how far beside the number a bracket stands, and how high it is. The width of a letter is only roughly known.
const AWAY: f64 = 1.7;
const HIGH: [f64; 2] = [0.9, 2.4];

struct Half {
    x: f64,
    low: f64,
    high: f64,
    own: Vec<Shape>,
}

/// The brackets of one side, between u0 and u1. `side` is 1 for "[" and -1 for "]": where its level ends point.
fn halves(ground: &Ground, r: &Run, [u0, u1]: [f64; 2], side: f64) -> Vec<Half> {
    let em = r.size;
    let slip = 0.06 * em;
    let room = 0.6 * em;
    let (v0, v1) = (r.y - HIGH[1] * em, r.y + HIGH[1] * em);
    let lines = r.lines(ground, r.area(u0 - room, u1 + room, v0, v1));
    let middle = r.y + 0.35 * em;
    let mut out = Vec::new();
    for (i, [a, b]) in &lines {
        let (x, low, high) = (a[0], a[1].min(b[1]), a[1].max(b[1]));
        let long = high - low;
        let is_upright =
            (a[0] - b[0]).abs() < slip && (HIGH[0] * em..=HIGH[1] * em).contains(&long);
        if !is_upright || x < u0 || x > u1 || low > middle || high < middle {
            continue;
        }
        // The level line that begins at this end, and goes to the side of the number for a short way.
        let end = |y: f64| {
            let corner: Point = [x, y];
            lines.iter().find(|(k, [p, q])| {
                let (near, far) = if distance(*p, corner) < distance(*q, corner) {
                    (p, q)
                } else {
                    (q, p)
                };
                let way = side * (far[0] - near[0]);
                k != i
                    && distance(*near, corner) < slip
                    && (near[1] - far[1]).abs() < slip
                    && way > 0.05 * long
                    && way < 0.4 * long
            })
        };
        if let (Some(foot), Some(head)) = (end(low), end(high)) {
            let own = [*i, foot.0, head.0].map(Shape::Line).to_vec();
            out.push(Half { x, low, high, own });
        }
    }
    out
}

/// Does this number stand between two such brackets, with nothing else drawn before it?
pub fn in_square(ground: &Ground, r: &Run) -> bool {
    let em = r.size;
    let left = halves(ground, r, [r.x0 - AWAY * em, r.x0 + 0.2 * em], 1.0);
    let right = halves(ground, r, [r.x1 - 0.5 * em, r.x1 + AWAY * em], -1.0);
    let alike =
        |a: &Half, b: &Half| (a.low - b.low).abs() < 0.1 * em && (a.high - b.high).abs() < 0.1 * em;
    left.iter().any(|a| {
        let own: HashSet<Shape> = a.own.iter().copied().collect();
        right.iter().any(|b| alike(a, b))
            && sign_but(ground, r, a.x, r.x0 + 0.1 * em, &own) == Sign::None
    })
}
