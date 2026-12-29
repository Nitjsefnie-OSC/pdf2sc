//! Is there a notch, a step or a flange of two given sides: one long side, and at an end of it a short one, each with its
//! corners round, cut or sharp? A long side that runs on past the dimension counts when both ends have their short side, or when
//! another one is as wide away and lines close both ends.
//! Provenance: port of `stepped` and `inside` in `web/page/read-times.js`, of this repository.

use super::geometry::{around, box_of, to_segment};
use super::ground::{Ground, Shape};
use super::pairs::Pair;
use super::strip::{SLIP, Side, Sides, Strip, apart};
use crate::shapes::{Point, distance};
use std::collections::HashMap;

/// Points: no hidden line has a longer gap, also when one of its strokes is not seen.
const DASH: f64 = 12.0;
/// Points: no stroke of a hidden line is longer.
const STROKE: f64 = 20.0;

/// The dimension lines of the sheet along this one, and the places of arrows at its two ends. They and the lines that lead to
/// them are no sides.
struct Dims {
    by: HashMap<i64, Vec<Side>>,
    tips: [Vec<f64>; 2],
}

fn key(v: f64) -> i64 {
    (v + 0.5).floor() as i64
}

impl Dims {
    fn new(strip: &Strip, pairs: &[Pair]) -> Self {
        let mut out = Self {
            by: HashMap::new(),
            tips: [Vec::new(), Vec::new()],
        };
        for d in pairs {
            let [a, b] = [d.p, d.q].map(|p| strip.local(p));
            for [u, v] in [a, b] {
                for (i, end) in [0.0, strip.long].into_iter().enumerate() {
                    if (u - end).abs() < 2.0 * SLIP {
                        out.tips[i].push(v);
                    }
                }
            }
            if (a[1] - b[1]).abs() <= 0.3 {
                let own = out.by.entry(key(a[1])).or_default();
                own.push(Side {
                    v: a[1],
                    from: a[0].min(b[0]) - 1.0,
                    to: a[0].max(b[0]) + 1.0,
                });
            }
        }
        out
    }

    fn has(&self, v: f64, from: f64, to: f64) -> bool {
        let k = key(v);
        let near = [k - 1, k, k + 1];
        let near = near.iter().filter_map(|k| self.by.get(k)).flatten();
        near.into_iter()
            .any(|d| (d.v - v).abs() < 0.3 && from > d.from && to < d.to)
    }
}

/// Does something else that is no dimension line touch the line `own` at this place?
fn touched(ground: &Ground, strip: &Strip, dims: &Dims, own: usize, [u, v]: Point) -> bool {
    let at = strip.at(u, v);
    let here = ground.near.within(around(at, 2.0 * SLIP));
    here.into_iter().any(|shape| match shape {
        Shape::Arc(i) => ground.arcs[i]
            .ends
            .iter()
            .any(|e| distance(*e, at) < 2.0 * SLIP),
        Shape::Line(i) => {
            let [p, q] = ground.lines[i].ends;
            if i == own || to_segment(at, p, q) > 2.0 * SLIP {
                return false;
            }
            let [a, b] = strip.line(i);
            let (from, to) = (a[0].min(b[0]), a[0].max(b[0]));
            to - from > 0.3 && !((a[1] - b[1]).abs() < 0.3 && dims.has(a[1], from, to))
        }
    })
}

/// Is the upright line `own` one of the single strokes of a hidden line? Another one as long goes on behind it, after a gap that is
/// shorter.
fn is_stroke(ground: &Ground, strip: &Strip, own: usize) -> bool {
    let [[u, a], [_, b]] = strip.line(own);
    let (low, high) = (a.min(b), a.max(b));
    let size = high - low;
    if size >= STROKE {
        return false;
    }
    let gap = size.min(DASH);
    let area = box_of(&[strip.at(u, low - gap), strip.at(u, high + gap)]);
    ground.near.within(area).into_iter().any(|shape| {
        let Shape::Line(i) = shape else { return false };
        let [c, d] = strip.line(i);
        let (from, to) = (c[1].min(d[1]), c[1].max(d[1]));
        i != own
            && [c, d].iter().all(|p| (p[0] - u).abs() < 0.3)
            && (to - from - size).abs() < 0.3
            && (from - high).max(low - to) > 0.3
    })
}

/// What is drawn at an end of the dimension.
#[derive(Clone, Copy)]
struct End {
    low: f64,
    high: f64,
    upright: bool,
}

struct Shaped {
    sides: Sides,
    ends: [Vec<End>; 2],
    long: f64,
    corner: f64,
}

impl Shaped {
    fn new(ground: &Ground, strip: &Strip, dims: &Dims, corner: f64) -> Self {
        let long = strip.long;
        let mut out = Self {
            sides: Sides::default(),
            ends: [Vec::new(), Vec::new()],
            long,
            corner,
        };
        let drawn = strip.all.iter().map(|shape| match shape {
            Shape::Line(i) => (strip.line(*i).to_vec(), true, Some(*i)),
            Shape::Arc(i) => (strip.arc(&ground.arcs[*i]), false, None),
        });
        let filled = strip.sides.iter().map(|s| (s.to_vec(), true, None));
        for (points, is_line, line) in drawn.chain(filled) {
            let [from, low, to, high] = box_of(&points);
            if is_line && high - low < 0.3 {
                if to.min(long) - from.max(0.0) >= SLIP && !dims.has(low, from, to) {
                    out.sides.add(low, from, to);
                }
                continue;
            }
            for (i, u) in [0.0, long].into_iter().enumerate() {
                if high - low < 0.3 || !points.iter().any(|p| (p[0] - u).abs() < SLIP) {
                    continue;
                }
                let upright = is_line && to - from < 0.3;
                // A line that leads to an arrow is known by its end, which touches nothing: a side goes on at both ends.
                let leads = |l: usize| {
                    let at_tip = |v: &f64| *v > low - SLIP && *v < high + SLIP;
                    let mut both = points.iter();
                    dims.tips[i].iter().any(at_tip)
                        && !both.all(|p| touched(ground, strip, dims, l, *p))
                        && !is_stroke(ground, strip, l)
                };
                if !(upright && line.is_some_and(leads)) {
                    out.ends[i].push(End { low, high, upright });
                }
            }
        }
        for list in &mut out.ends {
            list.sort_by(|a, b| a.low.total_cmp(&b.low));
        }
        out
    }

    /// Does an outline turn here with a sharp corner, at the end `i`? Then it does not go on to a side farther away.
    fn turns(&self, v: f64, i: usize) -> bool {
        let end = if i == 0 { 0.0 } else { self.long };
        let mut near = self.sides.near(v);
        near.any(|s| s.from < end + SLIP && s.to > end - SLIP)
    }

    /// Does what is drawn at this end go from one side to the other? `cut`: also what goes on beyond them. The marks in the
    /// middle of two holes above each other do not: there is nothing between them.
    fn closes(&self, i: usize, low: f64, high: f64, cut: bool) -> bool {
        let list = &self.ends[i];
        let is_here = |s: &End| {
            if cut {
                s.high > low && s.low < high
            } else {
                s.low > low - 2.0 * SLIP && s.high < high + 2.0 * SLIP
            }
        };
        // They are in the order of `low`, and a page can have many: only those that can be here are looked at.
        let first = if cut {
            0
        } else {
            list.partition_point(|s| s.low <= low - 2.0 * SLIP)
        };
        let last = list.partition_point(|s| s.low < high + 2.0 * SLIP);
        let here: Vec<End> = list[first.min(last)..last]
            .iter()
            .filter(|s| is_here(s))
            .copied()
            .collect();
        let starts = here.iter().any(|s| s.low <= low + self.corner);
        if !starts || !here.iter().any(|s| s.high >= high - self.corner) {
            return false;
        }
        let mut to = here[0].high;
        for s in &here {
            if s.low > to + DASH {
                return false;
            }
            to = to.max(s.high);
        }
        if (to < high - 2.0 * SLIP && self.turns(to, i))
            || (here[0].low > low + 2.0 * SLIP && self.turns(here[0].low, i))
        {
            return false;
        }
        // Only the round corner of a side that goes on beyond this place: that one is longer.
        let past = |s: &End| {
            s.upright
                && here
                    .iter()
                    .any(|h| (s.low - h.high).abs().min((s.high - h.low).abs()) < 2.0 * SLIP)
        };
        cut || here.iter().any(|s| s.upright) || !list.iter().any(|s| !is_here(s) && past(s))
    }
}

pub fn stepped(strip: &Strip, wide: f64, pairs: &[Pair]) -> bool {
    let long = strip.long;
    let dims = Dims::new(strip, pairs);
    let corner = long.min(wide) / 2.0 + 2.0 * SLIP;
    let shape = Shaped::new(strip.ground, strip, &dims, corner);
    // An inner corner of an open notch can be as large as the notch is deep.
    let most = wide.min(long / 2.0) + 2.0 * SLIP;
    let longer = shape.sides.over(most, long - most);
    let steps = longer.iter().any(|s| {
        [s.v, s.v - wide].into_iter().any(|low| {
            let closed = |i: usize| shape.closes(i, low, low + wide, false);
            if s.from > -2.0 * SLIP && s.to < long + 2.0 * SLIP {
                closed(0) || closed(1)
            } else {
                closed(0) && closed(1)
            }
        })
    });
    steps
        || apart(&longer, wide).into_iter().any(|[a, b]| {
            a != b
                && [0, 1]
                    .into_iter()
                    .all(|i| shape.closes(i, longer[a].v, longer[b].v, true))
        })
}
