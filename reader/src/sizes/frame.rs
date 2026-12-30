//! The frame of a sheet that fills only a part of its page, as on a film or a photo of a print: four long lines that meet at
//! their ends, with nearly all texts inside.
//! Provenance: own work for this repository; that a sheet has a border line around its drawing: GTRI Machine Services, Drafting
//! Standards (2011), section 2.3, page 2.

use super::geometry::{Area, holds};
use crate::shapes::Point;

/// A side is at least this share of the page long, and this share of it is drawn.
const LONG: f64 = 0.5;
const DRAWN: f64 = 0.8;
/// Its ends meet those of the next side within this share of the page.
const MEETS: f64 = 0.015;
/// This share of the texts stands inside.
const INSIDE: f64 = 0.8;
/// Pieces of sides that are looked at, and sides of each way.
const MOST: usize = 4000;
const SIDES: usize = 12;

/// A long line that can be in pieces: where it lies, and from where to where.
#[derive(Clone, Copy)]
struct Side {
    at: f64,
    from: f64,
    to: f64,
}

/// `i`: 0 for level lines, 1 for upright ones.
fn sides(lines: &[[Point; 2]], i: usize, size: [f64; 2]) -> Vec<Side> {
    let mut pieces: Vec<Side> = lines
        .iter()
        .filter(|[a, b]| (a[1 - i] - b[1 - i]).abs() < 1.0 && (a[i] - b[i]).abs() > 0.05 * size[i])
        .take(MOST)
        .map(|[a, b]| Side {
            at: 0.5 * (a[1 - i] + b[1 - i]),
            from: a[i].min(b[i]),
            to: a[i].max(b[i]),
        })
        .collect();
    pieces.sort_by(|a, b| a.at.total_cmp(&b.at));
    let mut out: Vec<(Side, f64)> = Vec::new();
    for p in pieces {
        let long = p.to - p.from;
        match out.last_mut().filter(|o| p.at - o.0.at < 1.0) {
            Some(o) => {
                o.0.from = o.0.from.min(p.from);
                o.0.to = o.0.to.max(p.to);
                o.1 += long;
            }
            None => out.push((p, long)),
        }
    }
    let whole = |o: &(Side, f64)| {
        let long = o.0.to - o.0.from;
        long > LONG * size[i] && o.1 > DRAWN * long
    };
    let mut out: Vec<Side> = out.into_iter().filter(whole).map(|o| o.0).collect();
    out.sort_by(|a, b| (b.to - b.from).total_cmp(&(a.to - a.from)));
    out.truncate(SIDES);
    out
}

/// `words`: the middle of each text of the page.
pub fn frame_of(lines: &[[Point; 2]], words: &[Point], size: [f64; 2]) -> Option<Area> {
    let (level, upright) = (sides(lines, 0, size), sides(lines, 1, size));
    let near = MEETS * size[0].max(size[1]);
    let meets = |a: f64, b: f64| (a - b).abs() < near;
    let mut best: Option<Area> = None;
    for (n, top) in level.iter().enumerate() {
        for low in &level[n + 1..] {
            let (top, low) = if top.at < low.at {
                (top, low)
            } else {
                (low, top)
            };
            if !meets(top.from, low.from) || !meets(top.to, low.to) {
                continue;
            }
            let joins = |s: &&Side, at: f64| {
                meets(s.at, at) && meets(s.from, top.at) && meets(s.to, low.at)
            };
            let left = upright.iter().find(|s| joins(s, top.from));
            let right = upright.iter().find(|s| joins(s, top.to));
            let (Some(left), Some(right)) = (left, right) else {
                continue;
            };
            let found = [left.at, top.at, right.at, low.at];
            let area = |b: &Area| (b[2] - b[0]) * (b[3] - b[1]);
            if best.is_none_or(|b| area(&b) < area(&found)) {
                best = Some(found);
            }
        }
    }
    best.filter(|b| {
        let inside = words.iter().filter(|p| holds(*b, **p, 0.0)).count();
        inside as f64 >= INSIDE * words.len() as f64
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame() -> Vec<[Point; 2]> {
        vec![
            [[200.0, 150.0], [800.0, 150.0]],
            // The lower side is in two pieces, as where a title block joins it.
            [[200.0, 650.0], [520.0, 650.0]],
            [[522.0, 650.0], [800.0, 650.0]],
            [[200.0, 150.0], [200.0, 650.0]],
            [[800.0, 150.0], [800.0, 650.0]],
        ]
    }

    #[test]
    fn a_frame_in_the_middle_of_a_page_is_found() {
        let words = [[300.0, 300.0], [700.0, 600.0]];
        let found = frame_of(&frame(), &words, [1000.0, 800.0]);
        assert_eq!(found, Some([200.0, 150.0, 800.0, 650.0]));
    }

    #[test]
    fn the_outline_of_a_part_with_its_sizes_around_it_is_no_frame() {
        let words = [
            [500.0, 100.0],
            [150.0, 400.0],
            [850.0, 400.0],
            [500.0, 400.0],
        ];
        assert_eq!(frame_of(&frame(), &words, [1000.0, 800.0]), None);
    }

    #[test]
    fn three_sides_are_no_frame() {
        let lines = &frame()[..4];
        assert_eq!(frame_of(lines, &[[300.0, 300.0]], [1000.0, 800.0]), None);
    }
}
