//! Slanted faces that two views cannot tell from steps (#362): without a view along an edge, a step and a slanted face from the outer
//! edge of its floor to the upper edge of its wall look alike. So each block of full or of empty boxes is tried with one half of it
//! full, cut along its diagonal, and the lines of both views are compared.
//! Provenance: original code; plane geometry.

use super::fit::Boxes;
use super::grid::{Mark, Net};
use std::ops::Range;

/// More blocks than this are not tried: then it counts as one that could be slanted.
const TRIES: usize = 20_000;

/// A block of boxes, of which one half is empty.
struct Block {
    /// The axis that the slanted face runs along, and the other two.
    along: usize,
    axes: [usize; 2],
    ranges: [Range<usize>; 3],
    /// At which end of the two axes the empty half has its square corner.
    high: [bool; 2],
}

/// A surface that the eye meets in a cell: how far along at the one side of the cell and at the other.
type Face = [f64; 2];

/// What two cells beside each other show at their common side: how far along, and how slanted.
fn at_side(row: &[Face], side: usize, wide: f64) -> Vec<Face> {
    let at = |f: &Face| [f[side], (f[1] - f[0]) / wide];
    row.iter().map(at).collect()
}

fn alike(a: Option<&Face>, b: Option<&Face>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-6),
        (None, None) => true,
        _ => false,
    }
}

impl Block {
    /// How far along `deep` the slanted face is at a place of the other axis.
    fn slanted(&self, net: &Net, deep: usize, at: f64) -> f64 {
        let other = 1 - deep;
        let ends = |a: usize| {
            let (axis, r) = (self.axes[a], &self.ranges[self.axes[a]]);
            let ends = [net.places[axis][r.start], net.places[axis][r.end]];
            // The end with the empty corner last.
            if self.high[a] {
                ends
            } else {
                [ends[1], ends[0]]
            }
        };
        let ([full, empty], [from, to]) = (ends(other), ends(deep));
        // Beside the empty corner nothing is left, at the other end all is there.
        to + (from - to) * (at - full) / (empty - full)
    }

    /// The faces behind each other in a cell of a view, the one next to the eye first.
    fn row(&self, net: &Net, full: &Boxes, view: usize, cell: [usize; 2]) -> Vec<Face> {
        let look = &net.looks[view];
        let mut place = [0; 3];
        (place[look.across[0]], place[look.across[1]]) = (cell[0], cell[1]);
        let Some(deep) = self.axes.iter().position(|a| *a == look.deep) else {
            return Vec::new();
        };
        let (other, range) = (self.axes[1 - deep], &self.ranges[look.deep]);
        let across = self.ranges[self.along].contains(&place[self.along])
            && self.ranges[other].contains(&place[other]);
        let sides = [0, 1].map(|i| net.places[other][place[other] + i]);
        let mut out: Vec<Face> = Vec::new();
        let mut add = |from: Face, to: Face| match out.last_mut() {
            Some(last) if alike(Some(last), Some(&from)) => *last = to,
            _ => out.extend([from, to]),
        };
        let mut t = 0;
        while t < net.n[look.deep] {
            place[look.deep] = t;
            if across && t == range.start {
                let face = sides.map(|at| self.slanted(net, deep, at));
                let ends = [range.start, range.end].map(|i| [net.places[look.deep][i]; 2]);
                if self.high[deep] {
                    add(ends[0], face);
                } else {
                    add(face, ends[1]);
                }
                t = range.end;
                continue;
            }
            if full[net.at(place)] {
                add(
                    [net.places[look.deep][t]; 2],
                    [net.places[look.deep][t + 1]; 2],
                );
            }
            t += 1;
        }
        if look.sign > 0.0 {
            out.reverse();
        }
        out
    }

    /// Whether the views show the same with this half of the block empty.
    fn fits(&self, net: &Net, full: &Boxes) -> bool {
        (0..net.looks.len()).all(|view| (0..2).all(|k| self.fits_along(net, full, view, k)))
    }

    fn fits_along(&self, net: &Net, full: &Boxes, view: usize, k: usize) -> bool {
        let look = &net.looks[view];
        let (axis, other) = (look.across[k], look.across[1 - k]);
        let (mine, beside) = (&self.ranges[axis], &self.ranges[other]);
        let row = |place: usize, along: usize| {
            let cell = if k == 0 {
                [place, along]
            } else {
                [along, place]
            };
            self.row(net, full, view, cell)
        };
        let wide = |a: usize, i: usize| net.places[a][i + 1] - net.places[a][i];
        mine.clone().chain([mine.end]).all(|place| {
            beside.clone().all(|along| {
                let before = place.checked_sub(1).map(|p| (p, row(p, along)));
                let after = (place < net.n[axis]).then(|| (place, row(place, along)));
                let side = |cell: Option<(usize, Vec<Face>)>, end: usize| match cell {
                    None => Vec::new(),
                    // The slanted face rises along this axis, or it is the same all along it.
                    Some((_, faces)) if axis == self.along => faces,
                    Some((p, faces)) => at_side(&faces, end, wide(axis, p)),
                };
                let (a, b) = (side(before, 1), side(after, 0));
                let all =
                    a.len() == b.len() && a.iter().zip(&b).all(|(x, y)| alike(Some(x), Some(y)));
                let drawn = look.mark(net.n, k, place, along);
                if !alike(a.first(), b.first()) {
                    drawn == Mark::Seen
                } else if all {
                    drawn == Mark::None
                } else {
                    drawn == Mark::Hidden || drawn == Mark::None && !look.shows_hidden
                }
            })
        })
    }

    /// A round or cut corner of a view that the slanted face would cut: that would show in the other view.
    fn cuts_a_corner(&self, net: &Net) -> bool {
        net.corners.iter().any(|c| {
            let look = &net.looks[c.view];
            (0..2).all(|k| {
                let r = &self.ranges[look.across[k]];
                r.contains(&c.cell[k]) && (c.at[k] == r.start || c.at[k] == r.end)
            })
        })
    }

    /// Whether nothing lies at the two outer sides of the empty half.
    fn is_open(&self, net: &Net, full: &Boxes) -> bool {
        (0..2).all(|a| {
            let axis = self.axes[a];
            let r = &self.ranges[axis];
            let beyond = if self.high[a] {
                Some(r.end).filter(|i| *i < net.n[axis])
            } else {
                r.start.checked_sub(1)
            };
            beyond.is_none_or(|i| {
                let mut ranges = self.ranges.clone();
                ranges[axis] = i..i + 1;
                boxes(net, &ranges).all(|b| !full[b])
            })
        })
    }
}

fn boxes<'a>(net: &'a Net, ranges: &'a [Range<usize>; 3]) -> impl Iterator<Item = usize> + 'a {
    let [x, y, z] = ranges.clone();
    z.flat_map(move |k| {
        let x = x.clone();
        y.clone()
            .flat_map(move |j| x.clone().map(move |i| net.at([i, j, k])))
    })
}

fn stretches(n: usize) -> impl Iterator<Item = Range<usize>> {
    (0..n).flat_map(move |from| (from + 1..=n).map(move |to| from..to))
}

/// A box of each block that could be slanted as well, with a face that both views look at. One that leans away from a view would end below
/// in a sharp edge: no plate is asked about that either.
pub fn slanted(net: &Net, full: &Boxes) -> Vec<usize> {
    let Some(along) = (0..3).find(|a| net.looks.iter().all(|l| l.deep != *a)) else {
        return Vec::new();
    };
    let axes = [(along + 1) % 3, (along + 2) % 3];
    let faces = |high: &[bool; 2]| {
        let looks = |a: usize| net.looks.iter().filter(move |l| l.deep == axes[a]);
        (0..2).all(|a| looks(a).any(|l| (l.sign > 0.0) == high[a]))
    };
    let mut out = Vec::new();
    let mut tries = 0;
    for p in stretches(net.n[axes[0]]) {
        for q in stretches(net.n[axes[1]]) {
            for r in stretches(net.n[along]) {
                let mut ranges = [0..0, 0..0, 0..0];
                ranges[axes[0]] = p.clone();
                ranges[axes[1]] = q.clone();
                ranges[along] = r;
                let first = net.at([0, 1, 2].map(|a| ranges[a].start));
                tries += 1;
                if tries > TRIES {
                    out.push(first);
                    return out;
                }
                if boxes(net, &ranges).any(|b| full[b] != full[first]) {
                    continue;
                }
                let ways = [[false, false], [false, true], [true, false], [true, true]];
                for high in ways.into_iter().filter(faces) {
                    let ranges = ranges.clone();
                    let block = Block {
                        along,
                        axes,
                        ranges,
                        high,
                    };
                    if block.is_open(net, full)
                        && !block.cuts_a_corner(net)
                        && block.fits(net, full)
                    {
                        out.push(first);
                    }
                }
            }
        }
    }
    out
}
