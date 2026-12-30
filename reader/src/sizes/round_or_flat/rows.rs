//! The lines of a page that run along a view or across it, sorted by their place, so that each size finds those at its two edges
//! and at its middle without going through the page.
//! Provenance: original code; plane geometry.

use super::super::geometry::{Area, box_of, cross, dot};
use super::super::ground::{Ground, Ink};
use super::super::near::Work;
use crate::shapes::Point;
use std::collections::HashSet;

/// Points: so far a line may be from the place where it is looked for.
pub const SLIP: f64 = 0.7;
/// Points: pieces of one line are no farther apart.
pub const GAP: f64 = 0.8;
/// Of the page: a longer line is one of the sheet's frame.
const FRAME: f64 = 0.8;

/// A part of a line: from, to.
pub type Part = [f64; 2];

/// A straight line at one place, from one end to the other.
#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub at: f64,
    pub part: Part,
    pub ink: Ink,
    pub line: usize,
}

/// All lines in the two ways of one dimension. `u` runs along the dimension, `v` across it, along the view that it measures.
pub struct Rows {
    pub way: Point,
    /// The lines that run across the dimension, by their u: the two edges, the centre line.
    pub sides: Vec<Row>,
    /// Those that run along it, by their v: the ends and the shoulders.
    pub faces: Vec<Row>,
    /// The full ones of them, with the pieces of one line put together.
    pub whole: Vec<(f64, Part)>,
    /// The extension lines among the sides.
    pub extensions: Vec<Row>,
    /// All others.
    pub slants: Vec<[Point; 2]>,
    /// What is looked at here counts for the page as all other searches do.
    pub work: Work,
}

fn row(line: usize, ink: Ink, [a, b]: [Point; 2], k: usize) -> Option<Row> {
    let long = (a[0] - b[0]).hypot(a[1] - b[1]);
    let is_level = (a[k] - b[k]).abs() < 0.3 && (a[1 - k] - b[1 - k]).abs() > 0.9 * long;
    is_level.then(|| Row {
        at: (a[k] + b[k]) / 2.0,
        part: [a[1 - k].min(b[1 - k]), a[1 - k].max(b[1 - k])],
        ink,
        line,
    })
}

impl Rows {
    /// `aside`: lines that belong to dimensions, and to no part.
    pub fn new(ground: &Ground, way: Point, aside: &HashSet<usize>) -> Self {
        let mut out = Self {
            way,
            sides: Vec::new(),
            faces: Vec::new(),
            whole: Vec::new(),
            extensions: Vec::new(),
            slants: Vec::new(),
            work: ground.work.clone(),
        };
        let most = FRAME * ground.width.min(ground.height);
        for (line, l) in ground.lines.iter().enumerate() {
            let ends = l.ends.map(|p| out.local(p));
            let long = (ends[0][0] - ends[1][0]).hypot(ends[0][1] - ends[1][1]);
            if long < 0.3 || long > most {
                continue;
            }
            let (side, face) = (row(line, l.ink, ends, 0), row(line, l.ink, ends, 1));
            match (side, face) {
                (Some(r), _) if aside.contains(&line) => out.extensions.push(r),
                _ if aside.contains(&line) => {}
                (Some(r), _) => out.sides.push(r),
                (_, Some(r)) => out.faces.push(r),
                _ => out.slants.push(ends),
            }
        }
        for rows in [&mut out.sides, &mut out.faces, &mut out.extensions] {
            rows.sort_by(|a, b| a.at.total_cmp(&b.at).then(a.part[0].total_cmp(&b.part[0])));
        }
        let full = out.faces.iter().filter(|r| r.ink == Ink::Full);
        let full: Vec<&Row> = full.collect();
        for level in full.chunk_by(|a, b| b.at - a.at < 0.3) {
            let parts = joined(level.iter().map(|r| r.part).collect(), GAP);
            out.whole
                .extend(parts.into_iter().map(|p| (level[0].at, p)));
        }
        out
    }

    pub fn local(&self, p: Point) -> Point {
        [dot(self.way, p), cross(self.way, p)]
    }

    /// The parts that are drawn across the dimension at this place. None when it was too much work: then the page has no result.
    pub fn sides_at(&self, place: f64, ink: Ink) -> Vec<Part> {
        if self.work.is_too_much() {
            return Vec::new();
        }
        self.work
            .add(between(&self.sides, place - SLIP, place + SLIP).len() + 1);
        drawn_at(&self.sides, place, ink)
    }

    /// A box in u and v around a box of the page.
    pub fn local_box(&self, [x0, y0, x1, y1]: Area) -> Area {
        box_of(&[[x0, y0], [x1, y0], [x1, y1], [x0, y1]].map(|p| self.local(p)))
    }
}

/// The rows from one place to another.
pub fn between(rows: &[Row], low: f64, high: f64) -> &[Row] {
    let from = rows.partition_point(|r| r.at < low);
    let to = rows.partition_point(|r| r.at <= high);
    &rows[from..to.max(from)]
}

/// The parts that are drawn at this place in this ink.
pub fn drawn_at(rows: &[Row], place: f64, ink: Ink) -> Vec<Part> {
    let own = between(rows, place - SLIP, place + SLIP).iter();
    joined(own.filter(|r| r.ink == ink).map(|r| r.part).collect(), GAP)
}

/// Parts of one line put together, over gaps of up to `gap`.
pub fn joined(mut parts: Vec<Part>, gap: f64) -> Vec<Part> {
    parts.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut out: Vec<Part> = Vec::new();
    for p in parts {
        match out.last_mut() {
            Some(last) if p[0] <= last[1] + gap => last[1] = last[1].max(p[1]),
            _ => out.push(p),
        }
    }
    out
}

/// What two lists have in common.
pub fn common(a: &[Part], b: &[Part]) -> Vec<Part> {
    let mut out = Vec::new();
    let (mut i, mut k) = (0, 0);
    while i < a.len() && k < b.len() {
        let part = [a[i][0].max(b[k][0]), a[i][1].min(b[k][1])];
        if part[1] > part[0] {
            out.push(part);
        }
        if a[i][1] < b[k][1] {
            i += 1;
        } else {
            k += 1;
        }
    }
    out
}

/// How much of `whole` these parts cover, from 0 to 1.
pub fn share(parts: &[Part], whole: Part) -> f64 {
    let own: f64 = common(parts, &[whole]).iter().map(|p| p[1] - p[0]).sum();
    own / (whole[1] - whole[0]).max(1e-6)
}

/// Do both begin and end at the same places?
pub fn alike(a: Part, b: Part) -> bool {
    (a[0] - b[0]).abs() < 1.5 && (a[1] - b[1]).abs() < 1.5
}

/// How far a place is from a part; 0 on it.
pub fn away(p: Part, place: f64) -> f64 {
    (p[0] - place).max(place - p[1]).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::{common, joined, share};

    #[test]
    fn parts_are_joined_and_compared() {
        let all = joined(vec![[10.0, 12.0], [0.0, 4.0], [4.5, 8.0]], 1.0);
        assert_eq!(all, [[0.0, 8.0], [10.0, 12.0]]);
        let both = common(&all, &[[2.0, 11.0]]);
        assert_eq!(both, [[2.0, 8.0], [10.0, 11.0]]);
        assert!((share(&all, [6.0, 10.0]) - 0.5).abs() < 1e-9);
    }
}
