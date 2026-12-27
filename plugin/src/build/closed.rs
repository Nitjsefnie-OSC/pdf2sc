//! Which lines close a shape by themselves (#78): what is left when each line with a loose end is taken away, again and
//! again. The lines of a size have loose ends, and an edge inside of a view hides nothing.
//! Provenance: original code; plane geometry, and the usual way to find what hangs together in a graph.

use super::frame::from_line;
use super::page::{Arc, Group, Line, P, TOUCH, bounds, dist, near};
use std::collections::BTreeSet;
use std::f64::consts::TAU;

pub type Bounds = [f64; 4];

/// So many times a place is compared with a line. A sheet that needs more is a question: SolidCraft ends a run that takes
/// too long, and then not even the sizes are shown.
const WORK: usize = 1_500_000;
/// The sheet is looked at in so many columns and rows, so that a place is compared only with what is near it.
const CELLS: usize = 128;

#[derive(Default)]
pub struct Closed {
    /// All that touches each other is one shape.
    pub whole: Vec<Bounds>,
    /// What goes on from end to end is one, also when it stands on a side of another one, such as the frame of a sheet.
    pub parts: Vec<Bounds>,
}

struct Item {
    /// None for a whole circle.
    ends: Option<[P; 2]>,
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
        self.ends.iter().flatten().any(|q| dist(p, *q) < TOUCH)
    }

    fn bounds(&self) -> Bounds {
        let spots = match self.arc {
            Some(c) => c.extremes(),
            None => self.pieces.iter().flat_map(|l| [l.0, l.1]).collect(),
        };
        bounds(&spots)
    }
}

fn rounded(all: [f64; 5]) -> [i64; 5] {
    all.map(|v| (v * 10.0).round() as i64)
}

fn items(groups: &[&Group]) -> Vec<Item> {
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

fn wider(a: Bounds, b: Bounds) -> Bounds {
    [
        a[0].min(b[0]),
        a[1].min(b[1]),
        a[2].max(b[2]),
        a[3].max(b[3]),
    ]
}

const NOTHING: Bounds = [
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

/// An end of one item that lies on another one. `both`: at an end of that too.
struct Met {
    end: usize,
    on: usize,
    both: bool,
}

/// None when there is too much to compare. The two ends of item i have the numbers 2i and 2i + 1.
fn met(items: &[Item]) -> Option<Vec<Met>> {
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
                    let both = other.at_end(*p);
                    let end = 2 * i + n;
                    out.push(Met { end, on, both });
                }
            }
        }
    }
    Some(out)
}

fn root(of: &mut [usize], mut i: usize) -> usize {
    while of[i] != i {
        of[i] = of[of[i]];
        i = of[i];
    }
    i
}

/// The boxes of what hangs together. What is only a line closes nothing.
fn boxes(
    items: &[Item],
    stays: &[bool],
    links: impl Iterator<Item = (usize, usize)>,
) -> Vec<Bounds> {
    let mut of: Vec<usize> = (0..items.len()).collect();
    for (i, k) in links {
        let (a, b) = (root(&mut of, i), root(&mut of, k));
        of[a.max(b)] = a.min(b);
    }
    let mut out = vec![NOTHING; items.len()];
    for i in (0..items.len()).filter(|i| stays[*i]) {
        let r = root(&mut of, i);
        out[r] = wider(out[r], items[i].bounds());
    }
    out.retain(|b| (0..2).all(|k| b[k + 2] - b[k] > TOUCH));
    out
}

/// The shapes that the lines of these groups close together, or None when there are too many lines close to each other.
pub fn closed_shapes(groups: &[&Group]) -> Option<Closed> {
    let items = items(groups);
    if items.is_empty() {
        return Some(Closed::default());
    }
    let met = met(&items)?;
    let mut holds = vec![0usize; 2 * items.len()];
    let mut ends_on: Vec<Vec<usize>> = vec![Vec::new(); items.len()];
    for m in &met {
        holds[m.end] += 1;
        ends_on[m.on].push(m.end);
    }
    let mut stays = vec![true; items.len()];
    let loose = |i: usize, holds: &[usize]| {
        items[i].ends.is_some() && holds[2 * i].min(holds[2 * i + 1]) == 0
    };
    let mut next: Vec<usize> = (0..items.len()).filter(|i| loose(*i, &holds)).collect();
    while let Some(i) = next.pop() {
        if !std::mem::replace(&mut stays[i], false) {
            continue;
        }
        for &end in &ends_on[i] {
            holds[end] -= 1;
            if holds[end] == 0 && stays[end / 2] {
                next.push(end / 2);
            }
        }
    }
    let links = |all: bool| {
        let kept = met.iter().filter(|m| stays[m.end / 2] && stays[m.on]);
        kept.filter(move |m| all || m.both)
            .map(|m| (m.end / 2, m.on))
    };
    Some(Closed {
        whole: boxes(&items, &stays, links(true)),
        parts: boxes(&items, &stays, links(false)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn whole(lines: &[[f64; 4]]) -> Vec<Bounds> {
        let group = Group {
            lines: lines.iter().map(|l| ([l[0], l[1]], [l[2], l[3]])).collect(),
            ..Group::default()
        };
        closed_shapes(&[&group]).unwrap().whole
    }

    const ROOF: [[f64; 4]; 3] = [
        [0.0, 0.0, 9.0, 0.0],
        [9.0, 0.0, 0.0, 9.0],
        [0.0, 9.0, 0.0, 0.0],
    ];

    #[test]
    fn the_lines_of_a_size_are_no_closed_shape_and_an_outline_is_one() {
        // Two rows of sizes between the same two extension lines, which go on behind them.
        let sizes = [
            [0.0, 0.0, 0.0, 50.0],
            [90.0, 0.0, 90.0, 50.0],
            [0.0, 20.0, 40.0, 20.0],
            [40.0, 20.0, 90.0, 20.0],
            [0.0, 44.0, 90.0, 44.0],
        ];
        assert!(whole(&sizes).is_empty());
        // Also when each line is there twice.
        assert!(whole(&[sizes, sizes].concat()).is_empty());
        assert_eq!(whole(&ROOF), [[0.0, 0.0, 9.0, 9.0]]);
    }

    #[test]
    fn a_round_is_as_large_as_it_is_and_a_line_can_end_on_it() {
        // Half of a circle that begins between the outermost places, with its straight side and an edge to its middle.
        let arc = |from: f64, sweep: f64| Arc {
            centre: [200.0, 200.0],
            radius: 100.0,
            from,
            sweep,
            id: 0,
        };
        let circle = Group {
            arcs: vec![arc(0.2, TAU)],
            ..Group::default()
        };
        let [b] = closed_shapes(&[&circle]).unwrap().whole[..] else {
            panic!("one shape")
        };
        assert!(
            b.iter()
                .zip([100.0, 100.0, 300.0, 300.0])
                .all(|(a, b)| near(*a, b, 0.01))
        );
        let half = arc(0.2, TAU / 2.0);
        let [p, q] = half.ends();
        let lines = [
            (p, q),
            ([200.0, 200.0], half.at(1.3)),
            ([200.0, 200.0], half.at(4.0)),
        ];
        let group = Group {
            arcs: vec![half],
            lines: lines[..2].to_vec(),
            ..Group::default()
        };
        assert_eq!(closed_shapes(&[&group]).unwrap().whole.len(), 1);
        assert_eq!(met(&items(&[&group])).unwrap().len(), 6);
        let beside = Group {
            lines: lines[1..].to_vec(),
            ..group
        };
        assert!(closed_shapes(&[&beside]).unwrap().whole.is_empty());
    }

    #[test]
    fn a_loose_end_takes_only_its_own_line_away() {
        let tail = [[9.0, 0.0, 30.0, 0.0], [30.0, 0.0, 40.0, 9.0]];
        let all = [&ROOF[..], &tail[..]].concat();
        assert_eq!(whole(&all), [[0.0, 0.0, 9.0, 9.0]]);
    }

    #[test]
    fn what_stands_on_the_side_of_another_shape_is_one_of_its_own_too() {
        let group = |lines: &[[f64; 4]]| Group {
            lines: lines.iter().map(|l| ([l[0], l[1]], [l[2], l[3]])).collect(),
            ..Group::default()
        };
        let frame = [
            [0.0, -50.0, 90.0, -50.0],
            [90.0, -50.0, 90.0, 50.0],
            [90.0, 50.0, 0.0, 50.0],
            [0.0, 50.0, 0.0, -50.0],
        ];
        let found = closed_shapes(&[&group(&ROOF), &group(&frame)]).unwrap();
        assert_eq!(found.whole, [[0.0, -50.0, 90.0, 50.0]]);
        assert_eq!(found.parts.len(), 2);
    }
}
