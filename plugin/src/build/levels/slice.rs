//! A slice of the part across a slanted line (#362): the cells of the net between two places along the line's edge, where each cell that the
//! line passes is cut in two. The net gets a place more wherever the line crosses it, so that it always goes from corner to corner.
//! What such a slice shows to an eye beside it follows from its corners: there is an edge where the skin does not go on straight.
//! Provenance: original code; plane geometry.

use super::grid::Mark;

/// Points: how far a corner of the net may be from the line that goes through it.
const ON: f64 = 0.7;

/// Which pieces of a slice are full.
pub type Bits = Vec<bool>;

/// What the skin of the part does at a corner.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Skin {
    Straight,
    Edge,
    /// Two pieces that touch there only.
    Pinch,
}

#[derive(Clone, Copy)]
enum To {
    Left,
    Right,
    Low,
    High,
}

/// The cells of a slice, and the line through them.
#[derive(Clone, PartialEq, Debug)]
pub struct Cut {
    /// How many cells there are in the two ways.
    pub n: [usize; 2],
    /// Each place, as the number of a place of the net. None: only the line crosses something there.
    pub places: [Vec<Option<usize>>; 2],
    /// The cell of the net that each cell lies in.
    pub of: [Vec<usize>; 2],
    /// The cell that the line passes, in each column.
    line: Vec<Option<usize>>,
    rising: bool,
}

/// A place where the line crosses the net: how far along, and which places of the net are there.
type Cross = ([f64; 2], [Option<usize>; 2]);

impl Cut {
    /// The line through two corners of the net, from edge to edge of the part. `a` is the one with the lower first place.
    pub fn new(net: [&[f64]; 2], a: [usize; 2], b: [usize; 2]) -> Cut {
        let at = |c: [usize; 2]| [net[0][c[0]], net[1][c[1]]];
        let (p, q) = (at(a), at(b));
        let slope = (q[1] - p[1]) / (q[0] - p[0]);
        let flat = 1.0 / slope.hypot(1.0);
        let mut all: Vec<Cross> = Vec::new();
        let last = net[1].len() - 1;
        for (i, x) in net[0].iter().enumerate() {
            let y = p[1] + (x - p[0]) * slope;
            let near = |j: &usize| (net[1][*j] - y).abs() * flat;
            let best = (0..=last).min_by(|a, b| near(a).total_cmp(&near(b)));
            let best = best.filter(|j| near(j) < ON);
            if best.is_some() || net[1][0] < y && y < net[1][last] {
                all.push(([*x, best.map_or(y, |j| net[1][j])], [Some(i), best]));
            }
        }
        let (low, high) = (net[0][0], net[0][net[0].len() - 1]);
        for (j, y) in net[1].iter().enumerate() {
            let x = p[0] + (y - p[1]) / slope;
            let is_there = all.iter().any(|c| c.1[1] == Some(j));
            if !is_there && low < x && x < high {
                all.push(([x, *y], [None, Some(j)]));
            }
        }
        all.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]));
        let places = [0, 1].map(|k| {
            let own = net[k].iter().enumerate().map(|(i, x)| (*x, Some(i)));
            let new = all.iter().filter(|c| c.1[k].is_none());
            let mut out: Vec<(f64, Option<usize>)> =
                own.chain(new.map(|c| (c.0[k], None))).collect();
            out.sort_by(|a, b| a.0.total_cmp(&b.0));
            out
        });
        let n = [0, 1].map(|k: usize| places[k].len() - 1);
        let mut line = vec![None; n[0]];
        let number = |c: &Cross, k: usize| {
            let is = |p: &(f64, Option<usize>)| match c.1[k] {
                Some(i) => p.1 == Some(i),
                None => p.1.is_none() && p.0 == c.0[k],
            };
            places[k].iter().position(is).unwrap_or(0)
        };
        for two in all.windows(2) {
            let (x, y) = (
                number(&two[0], 0),
                number(&two[0], 1).min(number(&two[1], 1)),
            );
            if x < n[0] && y < n[1] {
                line[x] = Some(y);
            }
        }
        let of = [0, 1].map(|k: usize| {
            let mut now = 0;
            let cell = |p: &(f64, Option<usize>)| {
                now = p.1.unwrap_or(now);
                now
            };
            places[k][..n[k]].iter().map(cell).collect()
        });
        Cut {
            n,
            places: places.map(|all| all.into_iter().map(|p| p.1).collect()),
            of,
            line,
            rising: slope > 0.0,
        }
    }

    /// How many numbers there are for pieces. The upper piece of a cut cell has the last one of its column.
    pub fn many(&self) -> usize {
        self.n[0] * (self.n[1] + 1)
    }

    /// The pieces of a cell: below the line and above it. They are one where the line does not pass.
    pub fn pieces(&self, [i, j]: [usize; 2]) -> [usize; 2] {
        let first = i * (self.n[1] + 1);
        let high = if self.line[i] == Some(j) {
            self.n[1]
        } else {
            j
        };
        [first + j, first + high]
    }

    /// The cells that the line passes.
    pub fn passed(&self) -> impl Iterator<Item = [usize; 2]> + '_ {
        let cell = |(i, j): (usize, &Option<usize>)| Some([i, (*j)?]);
        self.line.iter().enumerate().filter_map(cell)
    }

    /// The corners of the cells that the line goes through, each once.
    pub fn corners(&self) -> Vec<[usize; 2]> {
        let (from, to) = (usize::from(!self.rising), usize::from(self.rising));
        let mut out: Vec<[usize; 2]> = self
            .passed()
            .flat_map(|[i, j]| [[i, j + from], [i + 1, j + to]])
            .collect();
        out.dedup();
        out
    }

    /// Whether somewhere the line is the skin of the part.
    pub fn is_slanted(&self, bits: &Bits) -> bool {
        self.passed().any(|c| {
            let [low, high] = self.pieces(c);
            bits[low] != bits[high]
        })
    }

    /// The piece that lies along this side of a cell.
    fn beside(&self, cell: [usize; 2], to: To) -> usize {
        let [low, high] = self.pieces(cell);
        match (to, self.rising) {
            (To::Low, _) | (To::Right, true) | (To::Left, false) => low,
            _ => high,
        }
    }

    /// The pairs of pieces that share a side.
    pub fn neighbours(&self) -> Vec<[usize; 2]> {
        let mut out: Vec<[usize; 2]> = self.passed().map(|c| self.pieces(c)).collect();
        for i in 0..self.n[0] {
            for j in 0..self.n[1] {
                if i + 1 < self.n[0] {
                    out.push([
                        self.beside([i, j], To::Right),
                        self.beside([i + 1, j], To::Left),
                    ]);
                }
                if j + 1 < self.n[1] {
                    out.push([
                        self.beside([i, j], To::High),
                        self.beside([i, j + 1], To::Low),
                    ]);
                }
            }
        }
        out
    }

    /// The skin at the corner where these two places cross.
    pub fn skin(&self, bits: &Bits, [i, j]: [usize; 2]) -> Skin {
        // Around the corner in eighths of a turn, from the right against the clock: where each piece begins.
        let mut around: [Option<bool>; 8] = [None; 8];
        let mut put = |cell: [Option<usize>; 2], at: usize, passes: bool, one: To, two: [To; 2]| {
            let cell = match cell {
                [Some(i), Some(j)] if i < self.n[0] && j < self.n[1] => [i, j],
                _ => {
                    around[at] = Some(false);
                    return;
                }
            };
            let bit = |to: To| {
                let [low, high] = self.pieces(cell);
                bits[if matches!(to, To::High) { high } else { low }]
            };
            if passes && self.line[cell[0]] == Some(cell[1]) {
                around[at] = Some(bit(two[0]));
                around[at + 1] = Some(bit(two[1]));
            } else {
                around[at] = Some(bit(one));
            }
        };
        let (left, below) = (i.checked_sub(1), j.checked_sub(1));
        let (up, down) = (self.rising, !self.rising);
        put([Some(i), Some(j)], 0, up, To::Low, [To::Low, To::High]);
        put([left, Some(j)], 2, down, To::Low, [To::High, To::Low]);
        put([left, below], 4, up, To::High, [To::High, To::Low]);
        put([Some(i), below], 6, down, To::High, [To::Low, To::High]);
        let there: Vec<(usize, bool)> = around
            .iter()
            .enumerate()
            .filter_map(|(at, bit)| Some((at, (*bit)?)))
            .collect();
        let before = |k: usize| there[(k + there.len() - 1) % there.len()].1;
        let turns: Vec<usize> = (0..there.len())
            .filter(|k| there[*k].1 != before(*k))
            .map(|k| there[k].0)
            .collect();
        match turns.as_slice() {
            [] => Skin::Straight,
            [a, b] if b - a == 4 => Skin::Straight,
            [_, _] => Skin::Edge,
            _ => Skin::Pinch,
        }
    }

    /// The pieces beside a place, on both sides of it, from a corner on to the eye. `deep`: the way that the eye looks; `up`: it stands at
    /// the far end of that way.
    fn is_open(&self, bits: &Bits, corner: [usize; 2], deep: usize, up: bool) -> bool {
        let across = 1 - deep;
        let range = if up {
            corner[deep]..self.n[deep]
        } else {
            0..corner[deep]
        };
        let row = |at: Option<usize>, to: To| {
            at.filter(|a| *a < self.n[across]).is_none_or(|a| {
                range.clone().all(|t| {
                    let cell = if deep == 1 { [a, t] } else { [t, a] };
                    !bits[self.beside(cell, to)]
                })
            })
        };
        let [before, after] = if deep == 1 {
            [To::Right, To::Left]
        } else {
            [To::High, To::Low]
        };
        row(corner[across].checked_sub(1), before) || row(Some(corner[across]), after)
    }

    /// What an eye that looks along `deep` sees at a place across: a line, a hidden one or none.
    pub fn shows(&self, bits: &Bits, deep: usize, up: bool, place: usize) -> Mark {
        let corner = |t: usize| if deep == 1 { [place, t] } else { [t, place] };
        let edges = (0..=self.n[deep]).map(corner);
        let edges = edges.filter(|c| self.skin(bits, *c) == Skin::Edge);
        let mark = |c| match self.is_open(bits, c, deep, up) {
            true => Mark::Seen,
            false => Mark::Hidden,
        };
        edges.map(mark).max().unwrap_or(Mark::None)
    }

    /// What it sees between two slices, at a cell across: they have the same pieces, so only the first that differs counts.
    pub fn between(&self, two: [&Bits; 2], deep: usize, up: bool, across: usize) -> Mark {
        let mut row = Vec::new();
        for t in 0..self.n[deep] {
            let cell = if deep == 1 { [across, t] } else { [t, across] };
            let [low, high] = self.pieces(cell);
            // Along the first way a line that falls has its lower piece first.
            let turned = deep == 0 && self.rising;
            row.extend(if turned { [high, low] } else { [low, high] });
        }
        if up {
            row.reverse();
        }
        let Some(at) = row.iter().position(|r| two[0][*r] != two[1][*r]) else {
            return Mark::None;
        };
        match row[..at].iter().any(|r| two[0][*r]) {
            true => Mark::Hidden,
            false => Mark::Seen,
        }
    }
}
