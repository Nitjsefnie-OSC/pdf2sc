//! Slanted faces that two views cannot tell from steps (#362). Without a view along an edge, a step and a slanted face can show the same
//! lines, at each of the edges and on each side that the views do not look at. So for each line that a slanted face could lie on, all parts
//! are looked for that have such a face there and show the lines of the sheet: first each slice across the edge for itself (slice.rs),
//! then those that fit beside each other (join.rs). One slanted plane is tried at a time.
//! Provenance: original code; the usual search that tries and goes back (backtracking).

use super::fit::Boxes;
use super::grid::{Mark, Net};
use super::slice::{Bits, Cut, Skin};

/// More than this, about half a second, is not tried, and more ways to fill a slice are not told apart: then it counts as one that could be slanted.
const TRIES: usize = 2_000_000;
const SLICES: usize = 200;
/// So many slanted faces are enough for the report.
const ENOUGH: usize = 4;

/// The search has no end in time.
pub struct TooMany;

/// One view as a slice sees it.
pub struct Eye {
    pub look: usize,
    /// Which of the two ways across the edge it looks along, and whether it stands at the far end of that way.
    pub deep: usize,
    pub up: bool,
}

pub struct Search<'a> {
    pub net: &'a Net,
    full: &'a Boxes,
    /// The axis along the edge, and the two across it.
    pub along: usize,
    pub axes: [usize; 2],
    pub eyes: Vec<Eye>,
    left: usize,
}

/// Whether a view that has this line here can show that. `before`: what the part that is built shows there. A view without any hidden line
/// may have left one out, but only where it left out one of that part too.
pub fn can_be(drawn: Mark, shows_hidden: bool, now: Mark, before: Mark) -> bool {
    now == drawn || drawn == Mark::None && !shows_hidden && now == Mark::Hidden && before == now
}

impl Search<'_> {
    /// Counts what was done: once for each few cells that were looked at.
    pub fn tries(&mut self, cells: usize) -> Result<(), TooMany> {
        let done = 1 + cells / 8;
        self.left = self.left.checked_sub(done).ok_or(TooMany)?;
        Ok(())
    }

    /// The line of a view at a place across the edge, in a slice; or between two slices, at a cell across.
    pub fn drawn(&self, eye: &Eye, axis: usize, place: usize, cell: usize) -> Mark {
        let look = &self.net.looks[eye.look];
        let k = usize::from(look.across[1] == axis);
        look.mark(self.net.n, k, place, cell)
    }

    /// The part that is built, as the pieces of a slice.
    pub fn built(&self, cut: &Cut, slice: usize) -> Bits {
        let mut bits = vec![false; cut.many()];
        for (i, p) in cut.of[0].iter().enumerate() {
            for (j, q) in cut.of[1].iter().enumerate() {
                let mut c = [slice; 3];
                (c[self.axes[0]], c[self.axes[1]]) = (*p, *q);
                for piece in cut.pieces([i, j]) {
                    bits[piece] = self.full[self.net.at(c)];
                }
            }
        }
        bits
    }

    /// Whether the views have the line of this slice at a place across. `k`: the way that the place is counted in.
    fn is_drawn(
        &self,
        cut: &Cut,
        slice: usize,
        (bits, old): (&Bits, &Bits),
        k: usize,
        place: usize,
    ) -> bool {
        self.eyes.iter().filter(|e| e.deep != k).all(|e| {
            let now = cut.shows(bits, e.deep, e.up, place);
            let Some(own) = cut.places[k][place] else {
                return now == Mark::None;
            };
            let before = cut.shows(old, e.deep, e.up, place);
            let hidden = self.net.looks[e.look].shows_hidden;
            can_be(self.drawn(e, self.axes[k], own, slice), hidden, now, before)
        })
    }

    /// Where an edge along the slice may be at all, for each place of the two ways.
    fn edges(&self, cut: &Cut, slice: usize, old: &Bits) -> [Vec<bool>; 2] {
        [0, 1].map(|k| {
            let may = |(place, own): (usize, &Option<usize>)| {
                let Some(own) = *own else { return false };
                self.eyes.iter().filter(|e| e.deep != k).all(|e| {
                    self.drawn(e, self.axes[k], own, slice) != Mark::None
                        || !self.net.looks[e.look].shows_hidden
                            && cut.shows(old, e.deep, e.up, place) == Mark::Hidden
                })
            };
            cut.places[k].iter().enumerate().map(may).collect()
        })
    }

    /// Whether a slanted face could begin and end on the line in this slice: the views allow an edge at two of its corners.
    pub fn has_room(&self, cut: &Cut, slice: usize) -> bool {
        let may = self.edges(cut, slice, &self.built(cut, slice));
        let corners = cut.corners();
        corners
            .iter()
            .filter(|c| may[0][c[0]] && may[1][c[1]])
            .count()
            > 1
    }

    /// All ways to fill a slice that show what the views show there.
    pub fn slices(&mut self, cut: &Cut, slice: usize) -> Result<Vec<Bits>, TooMany> {
        self.tries(cut.many())?;
        let old = self.built(cut, slice);
        let may = self.edges(cut, slice, &old);
        let mut order: Vec<([usize; 2], usize, bool)> = Vec::new();
        for i in 0..cut.n[0] {
            for j in 0..cut.n[1] {
                let [low, high] = cut.pieces([i, j]);
                order.push(([i, j], low, low == high));
                if low != high {
                    order.push(([i, j], high, true));
                }
            }
        }
        let mut found = Vec::new();
        let mut now = vec![false; cut.many()];
        // How far the search is, and what is tried there next.
        let mut next: Vec<u8> = vec![0];
        while let Some(tried) = next.pop() {
            let at = next.len();
            let ([i, j], piece, is_last) = order[at];
            now[piece] = tried == 1;
            if tried > 1 {
                now[piece] = false;
                continue;
            }
            self.tries(1)?;
            next.push(tried + 1);
            let fits = |c: [usize; 2]| match cut.skin(&now, c) {
                Skin::Straight => true,
                Skin::Edge => may[0][c[0]] && may[1][c[1]],
                Skin::Pinch => false,
            };
            let (right, top) = (i + 1 == cut.n[0], j + 1 == cut.n[1]);
            let ok = !is_last
                || fits([i, j])
                    && (!top || fits([i, j + 1]))
                    && (!right || fits([i + 1, j]))
                    && (!(right && top) || fits([i + 1, j + 1]))
                    && (!top || self.is_drawn(cut, slice, (&now, &old), 0, i));
            if !ok {
                continue;
            }
            if at + 1 < order.len() {
                next.push(0);
                continue;
            }
            let all = (0..=cut.n[1]).all(|j| self.is_drawn(cut, slice, (&now, &old), 1, j));
            if all && self.is_drawn(cut, slice, (&now, &old), 0, cut.n[0]) {
                found.push(now.clone());
                if found.len() > SLICES {
                    return Err(TooMany);
                }
            }
        }
        Ok(found)
    }

    /// The lines that a slanted face could lie on: from corner to corner of the net, where the views have an edge at both.
    fn lines(&self) -> Vec<[[usize; 2]; 2]> {
        let places = self.axes.map(|a| self.net.places[a].as_slice());
        let mut out: Vec<[[usize; 2]; 2]> = Vec::new();
        let last = [0, 1].map(|k: usize| places[k].len() - 1);
        // Any line will do to look at the net itself.
        let plain = Cut::new(places, [0, 0], last);
        for slice in 0..self.net.n[self.along] {
            let may = self.edges(&plain, slice, &self.built(&plain, slice));
            let own = [0, 1].map(|k: usize| {
                let all = plain.places[k].iter().zip(&may[k]);
                all.filter_map(|(p, may)| p.filter(|_| *may))
                    .collect::<Vec<usize>>()
            });
            for (n, a) in own[0].iter().enumerate() {
                for b in &own[0][n + 1..] {
                    for c in &own[1] {
                        for d in own[1].iter().filter(|d| *d != c) {
                            let line = [[*a, *c], [*b, *d]];
                            if !out.contains(&line) {
                                out.push(line);
                            }
                        }
                    }
                }
            }
        }
        out
    }
}

/// A box of each area that could have a slanted side as well. Empty: no part with one slanted plane shows the lines of these views.
pub fn slanted(net: &Net, full: &Boxes) -> Vec<usize> {
    let Some(along) = (0..3).find(|a| net.looks.iter().all(|l| l.deep != *a)) else {
        return Vec::new();
    };
    let axes = [(along + 1) % 3, (along + 2) % 3];
    let eye = |(look, l): (usize, &super::grid::Look)| Eye {
        look,
        deep: usize::from(l.deep == axes[1]),
        up: l.sign > 0.0,
    };
    let mut search = Search {
        net,
        full,
        along,
        axes,
        eyes: net.looks.iter().enumerate().map(eye).collect(),
        left: TRIES,
    };
    let places = axes.map(|a| net.places[a].as_slice());
    let mut out = Vec::new();
    let mut done: Vec<Cut> = Vec::new();
    for [a, b] in search.lines() {
        let cut = Cut::new(places, a, b);
        // The same line through two other corners.
        if done.contains(&cut) {
            continue;
        }
        let found = search.with_line(&cut);
        done.push(cut);
        match found {
            Ok(None) => {}
            Ok(Some(new)) => {
                if !out.contains(&new) {
                    out.push(new);
                }
            }
            Err(TooMany) => {
                out.extend(full.iter().position(|f| *f));
                return out;
            }
        }
        if out.len() >= ENOUGH {
            break;
        }
    }
    out
}
