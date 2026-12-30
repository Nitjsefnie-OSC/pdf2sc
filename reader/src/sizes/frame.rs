//! The frame of a sheet that fills only a part of its page, as on a film or a photo of a print: four long lines that meet at
//! their ends, with nearly all texts and the words of the title block inside. The outline of a large part can look the same, so what
//! belongs to a drawing must not stand outside: no arrow, no leader, no size and no word of a title block.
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
/// So many texts inside have a word of a title block, as many as make a block of a group of lines.
const TITLES: usize = 2;
/// Points: what ends so near to the frame ends at it.
const AT: f64 = 1.5;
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

/// A text of the page.
pub struct Words {
    pub middle: Point,
    /// It has a word of a title block.
    pub title: bool,
    /// It says by itself that it is about the shape: M6, 8 THK, R5.
    pub size: bool,
}

/// Does an arrow, or the line that leads from it to its words, reach out of the frame? `paths`: of each arrow, from the tip on. Arrows
/// at the middles of two opposite sides, from outside, belong to the frame: they center a film.
fn reaches_out(b: Area, paths: &[Vec<Point>]) -> bool {
    let is_mark = |path: &Vec<Point>, side: usize| {
        let (i, k) = (side % 2, 1 - side % 2);
        let slip = 0.03 * (b[k + 2] - b[k]);
        path.first().is_some_and(|p| {
            (p[i] - b[side]).abs() < AT && (p[k] - 0.5 * (b[k] + b[k + 2])).abs() < slip
        })
    };
    let marked = [0, 1, 2, 3].map(|side| paths.iter().any(|p| is_mark(p, side)));
    let centers = |p: &Vec<Point>| (0..4).any(|side| is_mark(p, side) && marked[(side + 2) % 4]);
    let out = |p: &Vec<Point>| p.iter().any(|q| !holds(b, *q, AT));
    paths.iter().any(|p| out(p) && !centers(p))
}

/// `paths`: from the tip of each arrow to its words, asked only when there is a rectangle that can be the frame.
pub fn frame_of(
    lines: &[[Point; 2]],
    words: &[Words],
    size: [f64; 2],
    paths: impl FnOnce() -> Vec<Vec<Point>>,
) -> Option<Area> {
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
        let (within, out): (Vec<_>, Vec<_>) = words.iter().partition(|w| holds(*b, w.middle, 0.0));
        within.len() as f64 >= INSIDE * words.len() as f64
            && within.iter().filter(|w| w.title).count() >= TITLES
            && !out.iter().any(|w| w.title || w.size)
            && !reaches_out(*b, &paths())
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

    const PAGE: [f64; 2] = [1000.0, 800.0];
    const FRAME: Area = [200.0, 150.0, 800.0, 650.0];

    /// Two words of a title block and eight other texts inside, and these outside.
    fn words(out: &[Words]) -> Vec<Words> {
        let one = |k: usize| Words {
            middle: [300.0 + 40.0 * k as f64, 600.0],
            title: k < 2,
            size: false,
        };
        let out = out.iter().map(|w| Words { ..*w });
        (0..10).map(one).chain(out).collect()
    }

    fn found(out: &[Words], paths: &[&[Point]]) -> Option<Area> {
        let paths = paths.iter().map(|p| p.to_vec()).collect();
        frame_of(&frame(), &words(out), PAGE, || paths)
    }

    const FILM: Words = Words {
        middle: [100.0, 400.0],
        title: false,
        size: false,
    };

    #[test]
    fn a_frame_in_the_middle_of_a_page_is_found() {
        assert_eq!(found(&[FILM], &[]), Some(FRAME));
        let inside = [[400.0, 300.0], [450.0, 300.0]];
        assert_eq!(found(&[], &[&inside]), Some(FRAME));
    }

    #[test]
    fn a_rectangle_with_most_texts_outside_or_no_title_block_is_no_frame() {
        assert_eq!(found(&[FILM, FILM, FILM], &[]), None);
        let mut plain = words(&[]);
        plain[0].title = false;
        assert_eq!(frame_of(&frame(), &plain, PAGE, Vec::new), None);
    }

    /// An overall length beside the outline, and a leader from a hole inside to its words outside.
    #[test]
    fn an_arrow_or_a_leader_outside_says_that_it_is_a_part() {
        assert_eq!(found(&[FILM], &[&[[200.0, 100.0], [800.0, 100.0]]]), None);
        let leader = [[700.0, 300.0], [780.0, 220.0], [840.0, 220.0]];
        assert_eq!(found(&[FILM], &[&leader]), None);
    }

    #[test]
    fn a_size_or_a_word_of_a_title_block_outside_says_so_too() {
        let size = Words { size: true, ..FILM };
        assert_eq!(found(&[size], &[]), None);
        let title = Words {
            title: true,
            ..FILM
        };
        assert_eq!(found(&[title], &[]), None);
    }

    #[test]
    fn arrows_that_center_a_film_belong_to_its_frame() {
        let left = [[200.0, 400.0], [150.0, 400.0]];
        let right = [[800.0, 401.0], [850.0, 401.0]];
        assert_eq!(found(&[], &[&left, &right]), Some(FRAME));
        // One alone is a leader to the edge of a part.
        assert_eq!(found(&[], &[&left]), None);
    }

    #[test]
    fn three_sides_are_no_frame() {
        let lines = &frame()[..4];
        assert_eq!(frame_of(lines, &words(&[]), PAGE, Vec::new), None);
    }
}
