//! Where the lines of a sheet meet: which ends lie on another line or arc (#78). Used to find closed shapes (closed.rs).
//! Provenance: original code; plane geometry. A place is compared only with what is in its cell of the sheet.

use super::bridges::Met;
use super::closed::Bounds;
use super::frame::from_line;
use super::page::{Arc, Group, Line, P, TOUCH, bounds, dist, near};
use std::collections::BTreeSet;
use std::f64::consts::TAU;

/// So many times a place is compared with a line. A sheet that needs more is a question: SolidCraft ends a run that takes
/// too long, and then not even the sizes are shown.
const WORK: usize = 1_500_000;
/// The sheet is looked at in so many columns and rows, so that a place is compared only with what is near it.
const CELLS: usize = 128;

pub struct Item {
    /// None for a whole circle.
    pub ends: Option<[P; 2]>,
    pieces: Vec<Line>,
    /// None for a straight line, which is its one piece.
    arc: Option<Arc>,
}

impl Item {
    fn holds(&self, p: P) -> bool {
        let Some(c) = self.arc else {
            return self.pieces.iter().any(|l| from_line(p, *l) < TOUCH);
        };
        let turn = (p[1] - c.centre[1]).atan2(p[0] - c.centre[0]) - c.from;
        near(dist(p, c.centre), c.radius, TOUCH) && turn.rem_euclid(TAU) < c.sweep || self.at_end(p)
    }

    fn at_end(&self, p: P) -> bool {
        self.at_ends(p) != [false; 2]
    }

    fn at_ends(&self, p: P) -> [bool; 2] {
        self.ends
            .map_or([false; 2], |e| e.map(|q| dist(p, q) < TOUCH))
    }

    /// How far along it the nearest place to this one is, as a share.
    fn along(&self, p: P) -> f64 {
        if let Some(c) = self.arc {
            let turn = (p[1] - c.centre[1]).atan2(p[0] - c.centre[0]) - c.from;
            return (turn.rem_euclid(TAU) / c.sweep).min(1.0);
        }
        let (a, b) = self.pieces[0];
        let way = [b[0] - a[0], b[1] - a[1]];
        let far = (p[0] - a[0]) * way[0] + (p[1] - a[1]) * way[1];
        (far / (way[0] * way[0] + way[1] * way[1])).clamp(0.0, 1.0)
    }

    /// The piece of it between two shares.
    pub fn part(&self, [from, to]: [f64; 2]) -> Piece {
        let Some(c) = self.arc else {
            let (a, b) = self.pieces[0];
            let at = |t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
            return Piece::Line((at(from), at(to)));
        };
        Piece::Arc(Arc {
            from: c.from + c.sweep * from,
            sweep: c.sweep * (to - from),
            ..c
        })
    }

    pub fn bounds(&self) -> Bounds {
        self.part([0.0, 1.0]).bounds()
    }
}

pub enum Piece {
    Line(Line),
    Arc(Arc),
}

impl Piece {
    pub fn bounds(&self) -> Bounds {
        match self {
            Piece::Line((a, b)) => bounds(&[*a, *b]),
            Piece::Arc(c) => bounds(&c.extremes()),
        }
    }
}

fn rounded(all: [f64; 5]) -> [i64; 5] {
    all.map(|v| (v * 10.0).round() as i64)
}

pub fn items(groups: &[&Group]) -> Vec<Item> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for &(a, b) in groups.iter().flat_map(|g| &g.lines) {
        // The same line once more would hold the ends of the first one.
        let (p, q) = if a < b { (a, b) } else { (b, a) };
        if dist(a, b) > 0.05 && seen.insert(rounded([p[0], p[1], q[0], q[1], 0.0])) {
            out.push(Item {
                ends: Some([a, b]),
                pieces: vec![(a, b)],
                arc: None,
            });
        }
    }
    for c in groups.iter().flat_map(|g| &g.arcs) {
        let [from, sweep] = [c.from, c.sweep].map(|a| a * c.radius);
        if seen.insert(rounded([c.centre[0], c.centre[1], c.radius, from, sweep])) {
            out.push(Item {
                ends: (!c.whole()).then(|| c.ends()),
                pieces: c.pieces(),
                arc: Some(*c),
            });
        }
    }
    out
}

pub fn wider(a: Bounds, b: Bounds) -> Bounds {
    [
        a[0].min(b[0]),
        a[1].min(b[1]),
        a[2].max(b[2]),
        a[3].max(b[3]),
    ]
}

pub const NOTHING: Bounds = [
    f64::INFINITY,
    f64::INFINITY,
    f64::NEG_INFINITY,
    f64::NEG_INFINITY,
];

/// Which items are in each cell of the sheet.
struct Cells {
    low: P,
    wide: P,
    all: Vec<Vec<usize>>,
}

impl Cells {
    fn of(&self, k: usize, at: f64) -> usize {
        (((at - self.low[k]) / self.wide[k]).max(0.0) as usize).min(CELLS - 1)
    }

    fn new(items: &[Item]) -> Self {
        let b = items.iter().map(Item::bounds).fold(NOTHING, wider);
        let wide = [0, 1].map(|k| ((b[k + 2] - b[k]) / CELLS as f64).max(2.0 * TOUCH));
        let mut out = Cells {
            low: [b[0], b[1]],
            wide,
            all: vec![Vec::new(); CELLS * CELLS],
        };
        for (i, item) in items.iter().enumerate() {
            // The straight pieces of a round lie so far inside of it at most.
            let off = TOUCH + item.arc.map_or(0.0, |c| 0.02 * c.radius);
            for line in &item.pieces {
                out.add(i, *line, off);
            }
        }
        out
    }

    fn add(&mut self, i: usize, (a, b): Line, off: f64) {
        let (from, to) = (a[0].min(b[0]) - off, a[0].max(b[0]) + off);
        for x in self.of(0, from)..=self.of(0, to) {
            let left = self.low[0] + x as f64 * self.wide[0];
            // How far up and down the line comes within this column.
            let [p, q] = [left - off, left + self.wide[0] + off].map(|at| {
                let share = ((at - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
                a[1] + (b[1] - a[1]) * share
            });
            let steep = (b[0] - a[0]).abs() < 1e-9;
            let (p, q) = if steep { (a[1], b[1]) } else { (p, q) };
            for y in self.of(1, p.min(q) - off)..=self.of(1, p.max(q) + off) {
                let cell = &mut self.all[x * CELLS + y];
                if cell.last() != Some(&i) {
                    cell.push(i);
                }
            }
        }
    }

    fn at(&self, p: P) -> &[usize] {
        &self.all[self.of(0, p[0]) * CELLS + self.of(1, p[1])]
    }
}

/// None when there is too much to compare. The two ends of item i have the numbers 2i and 2i + 1.
pub fn met(items: &[Item]) -> Option<Vec<Met>> {
    let cells = Cells::new(items);
    let (mut out, mut work) = (Vec::new(), 0);
    for (i, item) in items.iter().enumerate() {
        for (n, p) in item.ends.iter().flatten().enumerate() {
            for &on in cells.at(*p).iter().filter(|k| **k != i) {
                let other = &items[on];
                work += 1;
                if work > WORK {
                    return None;
                }
                if other.holds(*p) {
                    out.push(Met {
                        end: 2 * i + n,
                        on,
                        at: other.at_ends(*p),
                        along: other.along(*p),
                    });
                }
            }
        }
    }
    Some(out)
}
