//! A side of the part that no view shows (#78). A square bar and a three-cornered one have the same two views when both show
//! only straight sides: nothing on the sheet says what the part looks like from its end, and that is a question.
//!
//! What answers it is a line that a slanted face from edge to edge would change. A step, a round or a slanted side in one
//! view would then have an edge of its own in the other one. The wall of a hole or a window would end before the face; so
//! walls have to reach both faces, and a hole that is not through says nothing about the face behind it.
//! Provenance: original code; plane geometry.

use super::outer::Loop;
use super::page::{Line, View, near};
use super::places::Solver;
use super::sides::{runs, toward};
use super::windows::{covered, crossings};
use super::{Res, measured, stop};

/// Points: two places that are one, and how far a wall lies at least from the sides of the part.
const SAME: f64 = 0.5;
const PIECE: f64 = 1.0;
/// Points: just beside a place.
const BESIDE: f64 = 0.25;

/// One view, with the paper's way that the open direction runs along.
struct Seen<'a> {
    view: &'a View,
    outline: &'a Loop,
    k: usize,
    /// The place on the page where the open direction begins, and its sign there.
    zero: f64,
    sign: f64,
    lines: Vec<Line>,
}

impl Seen<'_> {
    fn at(&self, along: f64) -> f64 {
        self.zero + self.sign * along
    }

    /// From where to where the part goes across the open direction, once or more.
    fn spans(&self, along: f64) -> Vec<f64> {
        crossings(self.outline, self.k, self.at(along))
    }

    /// The two straight sides of the view between two places, when it has no more than these.
    fn straight(&self, from: f64, to: f64) -> Option<[f64; 2]> {
        let &[low, high] = self.spans((from + to) / 2.0).as_slice() else {
            return None;
        };
        let same = |along: f64| same(&self.spans(along), &[low, high]);
        (same(from + BESIDE) && same(to - BESIDE)).then_some([low, high])
    }

    /// Whether lines part what lies on one side of this place from all that it touches on the other side.
    fn parted(&self, along: f64) -> bool {
        let (before, after) = (self.spans(along - BESIDE), self.spans(along + BESIDE));
        before.as_chunks::<2>().0.iter().all(|a| {
            after.as_chunks::<2>().0.iter().all(|b| {
                let (low, high) = (a[0].max(b[0]), a[1].min(b[1]));
                low > high || covered(&self.lines, self.k, self.at(along), low, high)
            })
        })
    }

    /// The places along the open direction where a hole or a window that lies between the two sides has a wall.
    fn walls(&self, [low, high]: [f64; 2]) -> Vec<f64> {
        let k = self.k;
        let inside = |v: f64| low + PIECE < v && v < high - PIECE;
        let level = |l: &&Line| near(l.0[k], l.1[k], 0.05);
        let lines = self.view.lines.iter().filter(level);
        let mut out: Vec<f64> = lines
            .filter(|l| inside(l.0[1 - k]) && inside(l.1[1 - k]))
            .map(|l| l.0[k])
            .collect();
        for c in &self.view.arcs {
            let far = |p: &[f64; 2]| near((p[k] - c.centre[k]).abs(), c.radius, 0.05);
            let spots = c.extremes().into_iter().filter(far);
            out.extend(spots.filter(|p| inside(p[1 - k])).map(|p| p[k]));
        }
        out.into_iter()
            .map(|p| (p - self.zero) * self.sign)
            .collect()
    }

    /// Whether a line at this place ends at each of the two sides.
    fn reached(&self, along: f64, sides: [f64; 2]) -> [bool; 2] {
        let k = self.k;
        let there = |p: f64| near(p, self.at(along), SAME);
        let lines = self.lines.iter().filter(|l| there(l.0[k]) && there(l.1[k]));
        let ends: Vec<f64> = lines.flat_map(|l| [l.0[1 - k], l.1[1 - k]]).collect();
        sides.map(|side| ends.iter().any(|e| near(*e, side, SAME)))
    }
}

fn same(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| near(*a, *b, SAME))
}

/// Whether walls in one of the views show that the part goes from side to side between these two places.
fn walled(seen: &[Seen], from: f64, to: f64, sides: &[[f64; 2]]) -> bool {
    (0..seen.len()).any(|i| {
        let mut shown = [false; 2];
        for (other, across) in seen.iter().zip(sides) {
            if toward(other.view.role).0 == toward(seen[i].view.role).0 {
                continue;
            }
            for wall in other.walls(*across) {
                if from - SAME < wall && wall < to + SAME {
                    let here = seen[i].reached(wall, sides[i]);
                    shown = [shown[0] || here[0], shown[1] || here[1]];
                }
            }
        }
        shown == [true, true]
    })
}

/// The question, when the views leave open what the part looks like from a side that none of them shows.
pub fn no_open_side(solver: &Solver, loops: &[Loop]) -> Res<()> {
    let shown = |axis: usize| solver.views.iter().any(|v| toward(v.role).0 == axis);
    let Some(open) = (0..3).find(|axis| !shown(*axis)) else {
        return Ok(());
    };
    let mut seen: Vec<Seen> = Vec::new();
    for (view, outline) in solver.views.iter().zip(loops) {
        let Some(k) = (0..2).find(|k| runs(view.role)[*k].0 == open) else {
            continue;
        };
        let sign = runs(view.role)[k].1;
        let (low, high) = [(view.x0, view.x1), (view.y0, view.y1)][k];
        seen.push(Seen {
            view,
            outline,
            k,
            zero: if sign > 0.0 { low } else { high },
            sign,
            lines: view.lines.iter().chain(&view.dashed).copied().collect(),
        });
    }
    let mut places: Vec<f64> = Vec::new();
    for s in &seen {
        let ends = s.lines.iter().flat_map(|l| [l.0, l.1]);
        let all = ends.chain(s.view.arcs.iter().flat_map(|c| c.extremes()));
        places.extend(all.map(|p| (p[s.k] - s.zero) * s.sign));
    }
    places.sort_by(f64::total_cmp);
    places.dedup_by(|a, b| near(*a, *b, 2.0 * BESIDE));
    // One face goes on from piece to piece until each view shows a line across the whole part.
    let parts = |along: &f64| seen.iter().all(|s| s.parted(*along));
    let last = places.len().saturating_sub(1);
    let mut start = 0;
    for end in 1..places.len() {
        if end < last && !parts(&places[end]) {
            continue;
        }
        let (from, to) = (places[start], places[end]);
        let pieces = places[start..=end].windows(2);
        let sides: Vec<Vec<[f64; 2]>> = pieces
            .map_while(|p| seen.iter().map(|s| s.straight(p[0], p[1])).collect())
            .collect();
        let like = |all: &Vec<[f64; 2]>| all.iter().zip(&sides[0]).all(|(a, b)| same(a, b));
        let plain = sides.len() == end - start && sides.iter().all(like);
        if plain && !walled(&seen, from, to, &sides[0]) {
            let side = ["from the right", "from above", "from the front"][open];
            let about = format!("{side}, for a piece {} long", measured(to - from));
            return Err(stop("a side that no view shows", &about));
        }
        start = end;
    }
    Ok(())
}
