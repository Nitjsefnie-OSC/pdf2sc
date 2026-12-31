//! The slices of a part with a slanted face (slant.rs), side by side along its edge (#362): which of them the views let lie beside each
//! other, and whether one row of them is one body.
//! Provenance: original code; the usual search that tries and goes back (backtracking).

use super::slant::{Search, TooMany, can_be};
use super::slice::{Bits, Cut};

impl Search<'_> {
    /// Whether two slices can lie side by side: `place` is where they meet along the edge.
    fn meet(
        &self,
        cut: &Cut,
        place: usize,
        two: [&Bits; 2],
        old: [&Bits; 2],
        sides: &[[usize; 2]],
    ) -> bool {
        let lines = self.eyes.iter().all(|e| {
            let k = 1 - e.deep;
            let hidden = self.net.looks[e.look].shows_hidden;
            cut.of[k].iter().enumerate().all(|(i, own)| {
                let now = cut.between(two, e.deep, e.up, i);
                let before = cut.between(old, e.deep, e.up, i);
                can_be(self.drawn(e, self.along, place, *own), hidden, now, before)
            })
        });
        // Pieces that touch in an edge only.
        let hangs = |[a, b]: &[usize; 2]| {
            let [p, q] = two;
            p[*a] == q[*b] && p[*b] == q[*a] && p[*a] != p[*b]
        };
        lines && !sides.iter().any(hangs) && !self.cuts_a_round(cut, place, two)
    }

    /// A round or cut corner of a view in the slanted face: the other view would show that as a curve or a slanted line.
    fn cuts_a_round(&self, cut: &Cut, place: usize, [a, b]: [&Bits; 2]) -> bool {
        self.net.corners.iter().any(|c| {
            let look = &self.net.looks[c.view];
            let k = usize::from(look.across[1] == self.along);
            let Some(way) = self.axes.iter().position(|a| *a == look.across[1 - k]) else {
                return false;
            };
            let here = |cell: &[usize; 2]| cut.of[way][cell[way]] == c.cell[1 - k];
            c.at[k] == place
                && cut.passed().filter(here).any(|cell| {
                    let [low, high] = cut.pieces(cell);
                    let slanted = a[low] != a[high] || b[low] != b[high];
                    slanted && (a[low], a[high]) != (b[low], b[high])
                })
        })
    }

    /// The first box in which a part with a slanted face on this line differs from the one that is built.
    pub fn with_line(&mut self, cut: &Cut) -> Result<Option<usize>, TooMany> {
        let long = self.net.n[self.along];
        let mut all: Vec<Vec<Bits>> = vec![Vec::new(); long];
        // First where the views leave room for a slanted face: mostly there is none, and then nothing else has to be tried.
        let room: Vec<bool> = (0..long).map(|s| self.has_room(cut, s)).collect();
        let mut is_slanted = false;
        for first in [true, false] {
            for slice in (0..long).filter(|s| room[*s] == first) {
                all[slice] = self.slices(cut, slice)?;
                if all[slice].is_empty() {
                    return Ok(None);
                }
                is_slanted |= all[slice].iter().any(|b| cut.is_slanted(b));
            }
            if !is_slanted {
                return Ok(None);
            }
        }
        let old: Vec<Bits> = (0..long).map(|s| self.built(cut, s)).collect();
        let (none, sides) = (vec![false; cut.many()], cut.neighbours());
        // From the last slice on: which ones can go on to the end, and whether with a slanted face.
        let mut ways: Vec<Vec<Vec<usize>>> = Vec::new();
        for slice in 0..long {
            let mut its = Vec::new();
            for bits in &all[slice] {
                if slice == 0 && !self.meet(cut, 0, [&none, bits], [&none, &old[0]], &sides) {
                    its.push(Vec::new());
                    continue;
                }
                let is_end = slice + 1 == long;
                let (after, old_after) = if is_end {
                    (std::slice::from_ref(&none), &none)
                } else {
                    (all[slice + 1].as_slice(), &old[slice + 1])
                };
                let mut to = Vec::new();
                for (n, other) in after.iter().enumerate() {
                    self.tries(cut.many())?;
                    if self.meet(
                        cut,
                        slice + 1,
                        [bits, other],
                        [&old[slice], old_after],
                        &sides,
                    ) {
                        to.push(n);
                    }
                }
                its.push(to);
            }
            ways.push(its);
        }
        let mut row: Vec<usize> = Vec::new();
        self.whole(cut, &all, &ways, &sides, &mut row)?;
        let differs = row.iter().enumerate().find_map(|(s, n)| {
            let piece = (0..cut.many()).find(|i| all[s][*n][*i] != old[s][*i])?;
            Some((s, piece))
        });
        Ok(differs.and_then(|(slice, piece)| {
            let cells = (0..cut.n[0]).flat_map(|i| (0..cut.n[1]).map(move |j| [i, j]));
            let cell = cells
                .into_iter()
                .find(|c| cut.pieces(*c).contains(&piece))?;
            let mut c = [slice; 3];
            for k in 0..2 {
                c[self.axes[k]] = cut.of[k][cell[k]];
            }
            Some(self.net.at(c))
        }))
    }

    /// Goes on with the slices in `row` until there is a whole part with a slanted face. True: `row` is one.
    fn whole(
        &mut self,
        cut: &Cut,
        all: &[Vec<Bits>],
        ways: &[Vec<Vec<usize>>],
        sides: &[[usize; 2]],
        row: &mut Vec<usize>,
    ) -> Result<bool, TooMany> {
        self.tries(cut.many())?;
        if row.len() == all.len() {
            let part: Vec<&Bits> = row.iter().zip(all).map(|(n, some)| &some[*n]).collect();
            return Ok(part.iter().any(|b| cut.is_slanted(b)) && is_one_body(&part, sides));
        }
        let next: Vec<usize> = match row.last() {
            Some(n) => ways[row.len() - 1][*n].clone(),
            None => (0..all[0].len()).collect(),
        };
        let own = &ways[row.len()];
        for n in next.into_iter().filter(|n| !own[*n].is_empty()) {
            row.push(n);
            if self.whole(cut, all, ways, sides, row)? {
                return Ok(true);
            }
            row.pop();
        }
        Ok(false)
    }
}

/// Whether all that is full hangs together. `sides`: the pieces of a slice that share one.
fn is_one_body(part: &[&Bits], sides: &[[usize; 2]]) -> bool {
    let many = part[0].len();
    let is = |i: usize| part[i / many][i % many];
    let mut seen = vec![false; part.len() * many];
    let Some(start) = (0..seen.len()).find(|i| is(*i)) else {
        return false;
    };
    seen[start] = true;
    let mut now = vec![start];
    while let Some(i) = now.pop() {
        let (slice, piece) = (i / many, i % many);
        let mut beside: Vec<usize> = Vec::new();
        for [a, b] in sides {
            if *a == piece {
                beside.push(slice * many + b);
            } else if *b == piece {
                beside.push(slice * many + a);
            }
        }
        beside.extend(i.checked_sub(many));
        beside.extend(Some(i + many).filter(|n| *n < seen.len()));
        for n in beside {
            if is(n) && !std::mem::replace(&mut seen[n], true) {
                now.push(n);
            }
        }
    }
    (0..seen.len()).all(|i| seen[i] || !is(i))
}
