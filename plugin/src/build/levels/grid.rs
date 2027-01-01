//! The views as a net (#362): the places of all their lines along the three axes divide the part into boxes, and each piece of a net
//! line of a view has a full line, a dashed one or none.
//! Provenance: original code; plane geometry.

use super::super::lost::ONE_PLACE;
use super::super::page::{Arc, P, View};
use super::super::sides::{page_at, place_on, runs, toward};
use super::super::{Res, stop};
use super::squares::{END, ONE, Piece, STRANGE, Square, squared, strange};

pub const TOO_MANY: &str = "more places of different height than can be tried";

/// Points: how far two places lie apart at least.
const APART: f64 = 1.0;
/// Points: how far the end of a dashed line may be from its place. It can end with a gap.
const GAP: f64 = 2.5;
/// Places along an axis, and boxes, that are looked through.
const PLACES: usize = 24;
const BOXES: usize = 2500;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Mark {
    None,
    Hidden,
    Seen,
}

/// A corner of a view that is round or cut.
#[derive(Clone, Debug)]
pub struct Corner {
    pub view: usize,
    /// The places of the square corner, along the paper's x and y.
    pub at: [usize; 2],
    /// Where the round or the cut begins and ends, on the page.
    pub ends: [P; 2],
    /// None: it is cut straight.
    pub arc: Option<Arc>,
    /// The cell beside the corner that is cut.
    pub cell: [usize; 2],
}

/// How one view looks at the net.
#[derive(Clone, Debug)]
pub struct Look {
    /// The axes along the paper's x and y, and the one along which it looks with its sign towards the eye.
    pub across: [usize; 2],
    pub deep: usize,
    pub sign: f64,
    /// For the paper's x and y: at each place along it, from box to box along the other.
    pub marks: [Vec<Mark>; 2],
    /// It has hidden lines of its own, so that one that is not there says something.
    pub shows_hidden: bool,
}

#[derive(Clone, Debug)]
pub struct Net {
    /// How many boxes there are along each axis.
    pub n: [usize; 3],
    /// Points from the lowest end of the part.
    pub places: [Vec<f64>; 3],
    pub looks: Vec<Look>,
    pub corners: Vec<Corner>,
}

/// The places of all lines along each axis.
fn places(views: &[View], pieces: &[Piece]) -> Res<[Vec<f64>; 3]> {
    let mut out: [Vec<f64>; 3] = Default::default();
    for p in pieces {
        let (axis, at) = place_on(&views[p.view], p.k, p.at);
        out[axis].push(at);
    }
    for all in &mut out {
        all.sort_by(f64::total_cmp);
        let mut heaps: Vec<Vec<f64>> = Vec::new();
        for at in all.iter() {
            match heaps.last_mut().filter(|h| at - h[0] < ONE) {
                Some(heap) => heap.push(*at),
                None => heaps.push(vec![*at]),
            }
        }
        let middle = |h: &Vec<f64>| h.iter().sum::<f64>() / h.len() as f64;
        *all = heaps.iter().map(middle).collect();
        if all.windows(2).any(|w| w[1] - w[0] < APART) {
            return Err(stop(ONE_PLACE, ""));
        }
        if all.len() > PLACES {
            return Err(stop(TOO_MANY, ""));
        }
    }
    Ok(out)
}

/// The place that is nearest, when it is not farther away than `by`.
fn nearest(places: &[f64], at: f64, by: f64) -> Option<usize> {
    let far = |i: &usize| (places[*i] - at).abs();
    let best = (0..places.len()).min_by(|a, b| far(a).total_cmp(&far(b)))?;
    (far(&best) < by).then_some(best)
}

impl Look {
    fn new(v: &View, n: [usize; 3]) -> Look {
        let across = runs(v.role).map(|r| r.0);
        let (deep, sign) = toward(v.role);
        let many = |k: usize| (n[across[k]] + 1) * n[across[1 - k]];
        Look {
            across,
            deep,
            sign,
            marks: [0, 1].map(|k| vec![Mark::None; many(k)]),
            shows_hidden: v.shows_hidden(),
        }
    }

    pub fn mark(&self, n: [usize; 3], k: usize, place: usize, along: usize) -> Mark {
        self.marks[k][place * n[self.across[1 - k]] + along]
    }
}

impl Net {
    /// `views`: with their roles.
    pub fn new(views: &[View]) -> Res<Net> {
        let (pieces, squares) = squared(views)?;
        let places = places(views, &pieces)?;
        let n = [0, 1, 2].map(|a: usize| places[a].len().saturating_sub(1));
        if n.contains(&0) {
            return Err(stop(STRANGE, ""));
        }
        if n.iter().product::<usize>() > BOXES {
            return Err(stop(TOO_MANY, ""));
        }
        let mut net = Net {
            n,
            looks: views.iter().map(|v| Look::new(v, n)).collect(),
            places,
            corners: Vec::new(),
        };
        for p in &pieces {
            net.draw(&views[p.view], p)?;
        }
        for s in &squares {
            let corner = net.corner(&views[s.view], s)?;
            net.corners.push(corner);
        }
        Ok(net)
    }

    fn draw(&mut self, v: &View, p: &Piece) -> Res<()> {
        let (axis, at) = place_on(v, p.k, p.at);
        let place = nearest(&self.places[axis], at, ONE);
        let by = if p.seen { END } else { GAP };
        let mut ends = p.ends.map(|e| {
            let (other, at) = place_on(v, 1 - p.k, e);
            nearest(&self.places[other], at, by)
        });
        ends.sort_unstable();
        let (Some(place), [Some(from), Some(to)]) = (place, ends) else {
            return Err(strange(v));
        };
        let look = &mut self.looks[p.view];
        let wide = self.n[look.across[1 - p.k]];
        let new = if p.seen { Mark::Seen } else { Mark::Hidden };
        for mark in &mut look.marks[p.k][place * wide + from..place * wide + to] {
            *mark = new.max(*mark);
        }
        Ok(())
    }

    fn corner(&self, v: &View, s: &Square) -> Res<Corner> {
        let look = &self.looks[s.view];
        let mut at = [0; 2];
        let mut cell = [0; 2];
        for k in 0..2 {
            let (axis, here) = place_on(v, k, s.corner[k]);
            at[k] = nearest(&self.places[axis], here, END).ok_or_else(|| strange(v))?;
            // The end along k lies on the side where the round or the cut is.
            let up = place_on(v, k, s.ends[k][k]).1 > here;
            let cells = self.n[look.across[k]];
            cell[k] = if up { at[k] } else { at[k].wrapping_sub(1) };
            if cell[k] >= cells {
                return Err(strange(v));
            }
        }
        Ok(Corner {
            view: s.view,
            at,
            ends: s.ends,
            arc: s.arc,
            cell,
        })
    }

    /// Whether no view has a hidden line.
    pub fn is_bare(&self) -> bool {
        !self.looks.iter().any(|l| l.shows_hidden)
    }

    /// The number of a box.
    pub fn at(&self, c: [usize; 3]) -> usize {
        c[0] + self.n[0] * (c[1] + self.n[1] * c[2])
    }

    pub fn boxes(&self) -> usize {
        self.n.iter().product()
    }

    /// The boxes behind each other in a cell of a view, the one next to the eye first.
    pub fn row(&self, view: usize, cell: [usize; 2]) -> Vec<usize> {
        let look = &self.looks[view];
        let deep = self.n[look.deep];
        let at = |t: usize| {
            let mut c = [0; 3];
            (c[look.across[0]], c[look.across[1]]) = (cell[0], cell[1]);
            c[look.deep] = if look.sign > 0.0 { deep - 1 - t } else { t };
            self.at(c)
        };
        (0..deep).map(at).collect()
    }

    /// How many cells a view has along the paper's x and y.
    pub fn cells(&self, view: usize) -> [usize; 2] {
        self.looks[view].across.map(|a| self.n[a])
    }

    /// A place of the net on the page, along the paper's k.
    pub fn on_page(&self, view: usize, v: &View, k: usize, place: usize) -> f64 {
        page_at(v, k, self.places[self.looks[view].across[k]][place])
    }
}
