//! Rounds that are drawn as many strokes, and the box around a number with its cells.
//! Provenance: port of `web/page/read-box.js`, of this repository.

use super::ground::Ground;
use super::run::Run;
use super::sign::Stroke;
use crate::shapes::{Point, circle, distance};
use std::collections::HashSet;
use std::f64::consts::{PI, TAU};

pub struct Ring {
    pub centre: Point,
    pub radius: f64,
    /// Which of the strokes it is made of.
    pub own: HashSet<usize>,
}

const PARTS: usize = 36;

/// How much of the way around is drawn, as a number of 36 parts, and how long the strokes are together.
fn drawn(strokes: &[Stroke], own: &[usize], centre: Point) -> (usize, f64) {
    let mut parts = HashSet::new();
    let mut long = 0.0;
    for i in own {
        let [a, b] = strokes[*i];
        long += distance(a, b);
        let [from, to] = [a, b].map(|x| (x[1] - centre[1]).atan2(x[0] - centre[0]));
        let turn = (to - from).sin().atan2((to - from).cos());
        let steps = (turn.abs() * PARTS as f64 / PI).ceil().max(1.0);
        for s in 0..=steps as usize {
            let at = (from + turn * s as f64 / steps) * PARTS as f64 / TAU;
            parts.insert((at.floor() as i64).rem_euclid(PARTS as i64));
        }
    }
    (parts.len(), long)
}

/// A round that a program drew as many separate strokes, whole or open where a slash crosses it. The circle goes through
/// three of its corners; nearly all of the way around has to be drawn.
pub fn ring_of(strokes: &[Stroke], em: f64) -> Option<Ring> {
    let short: Vec<usize> = (0..strokes.len())
        .filter(|i| distance(strokes[*i][0], strokes[*i][1]) < 0.32 * em)
        .collect();
    if short.len() < 7 {
        return None;
    }
    // From a few strokes that lie apart. More are not tried, so that no page can make this slow.
    let step = short.len().div_ceil(12);
    let some: Vec<Point> = short.iter().step_by(step).map(|i| strokes[*i][0]).collect();
    let mut best: Option<Ring> = None;
    for i in 0..some.len() {
        for k in i + 1..some.len() {
            for t in &some[k + 1..] {
                let Some((centre, radius)) = circle(some[i], some[k], *t) else {
                    continue;
                };
                if !(0.06 * em..=0.7 * em).contains(&radius) {
                    continue;
                }
                let on =
                    |x: Point| (distance(x, centre) - radius).abs() < 0.06 * radius + 0.01 * em;
                let own: Vec<usize> = short
                    .iter()
                    .copied()
                    .filter(|i| strokes[*i].iter().all(|p| on(*p)))
                    .collect();
                if own.len() < 7 || best.as_ref().is_some_and(|b| own.len() <= b.own.len()) {
                    continue;
                }
                // The strokes themselves have to be as long as the round, or it is one of dots.
                let (parts, long) = drawn(strokes, &own, centre);
                if parts as f64 >= 0.78 * PARTS as f64 && long > 0.75 * TAU * radius {
                    best = Some(Ring {
                        centre,
                        radius,
                        own: own.into_iter().collect(),
                    });
                }
            }
        }
    }
    best
}

/// The box that is drawn around a run. One cell: a basic size or a datum.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub posts: Vec<f64>,
    pub low: f64,
    pub high: f64,
}

impl Frame {
    pub fn cells(&self) -> usize {
        self.posts.len() - 1
    }

    pub fn x0(&self) -> f64 {
        self.posts[0]
    }

    pub fn x1(&self) -> f64 {
        self.posts[self.posts.len() - 1]
    }
}

pub fn frame(ground: &Ground, r: &Run) -> Option<Frame> {
    let em = r.size;
    let v = r.y + 0.35 * em;
    let close = r.area(
        r.x0 - 1.5 * em,
        r.x1 + 1.5 * em,
        r.y - 1.2 * em,
        r.y + 2.0 * em,
    );
    let flat: Vec<f64> = r
        .lines(ground, close)
        .into_iter()
        .filter(|(_, [a, b])| {
            (a[1] - b[1]).abs() < 0.3
                && a[0].min(b[0]) < r.x0 + 0.1 * em
                && a[0].max(b[0]) > r.x1 - 0.1 * em
        })
        .map(|(_, l)| l[0][1])
        .collect();
    let above = flat
        .iter()
        .copied()
        .filter(|y| *y > v + 0.3 * em && *y < r.y + 1.9 * em)
        .min_by(f64::total_cmp)?;
    let below = flat
        .iter()
        .copied()
        .filter(|y| *y < r.y + 0.05 * em && *y > r.y - 1.1 * em)
        .max_by(f64::total_cmp)?;
    // The posts end at both lines. From the cell of this text to both sides, as far as both lines go on.
    let wide = r.lines(
        ground,
        r.area(r.x0 - 12.0 * em, r.x1 + 12.0 * em, below, above),
    );
    let mut posts: Vec<f64> = wide
        .iter()
        .filter(|(_, [a, b])| {
            (a[0] - b[0]).abs() < 0.3
                && (a[1].min(b[1]) - below).abs() < 0.6
                && (a[1].max(b[1]) - above).abs() < 0.6
        })
        .map(|(_, l)| l[0][0])
        .collect();
    posts.sort_by(f64::total_cmp);
    posts.dedup_by(|b, a| *b - *a <= 1.0);
    let has = |y: f64, u0: f64, u1: f64| {
        wide.iter().any(|(_, [a, b])| {
            (a[1] - y).abs() < 0.3
                && (b[1] - y).abs() < 0.3
                && a[0].min(b[0]) < u0 + 1.0
                && a[0].max(b[0]) > u1 - 1.0
        })
    };
    let joined = |u0: f64, u1: f64| has(above, u0, u1) && has(below, u0, u1);
    let mut i = posts.iter().rposition(|x| *x < r.x0 + 0.3 * em)?;
    let mut k = posts.iter().position(|x| *x > r.x1 - 0.3 * em)?;
    if k <= i || !joined(posts[i], posts[k]) {
        return None;
    }
    while i > 0 && joined(posts[i - 1], posts[i]) {
        i -= 1;
    }
    while k + 1 < posts.len() && joined(posts[k], posts[k + 1]) {
        k += 1;
    }
    Some(Frame {
        posts: posts[i..=k].to_vec(),
        low: below,
        high: above,
    })
}
