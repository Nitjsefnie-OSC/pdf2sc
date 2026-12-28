//! How far apart two texts stand, and what belongs to the callout of a size without being near its number.
//! Provenance: port of `space`, `apart` and `further` in `web/page/read-beside.js`, of this repository. The distances were chosen on
//! our own drawings.

use super::geometry::{Area, box_of};
use super::near::Near;
use super::run::Run;
use crate::shapes::{Point, distance};
use std::collections::BTreeSet;

/// So many texts are named at one size.
pub const MOST: usize = 6;
/// Letters between two texts that go on in one row.
const ROW: f64 = 1.8;

/// A text around the sizes. `item`: when it is one of the items itself.
pub struct Spot<'a> {
    pub r: &'a Run,
    at: Point,
    reach: f64,
    /// It belongs to no callout: a text of the title block, a table, the edge or the scale.
    away: bool,
    pub item: Option<usize>,
}

pub fn spot(r: &Run, away: bool, item: Option<usize>) -> Spot<'_> {
    Spot {
        r,
        at: r.middle(),
        reach: (r.x1 - r.x0).hypot(r.high - r.low) / 2.0,
        away,
        item,
    }
}

/// The free space between two boxes [x0, low, x1, high], along the letters and across them.
pub fn space(a: Area, b: Area) -> [f64; 2] {
    [0, 1].map(|i| (a[i] - b[i + 2]).max(b[i] - a[i + 2]).max(0.0))
}

pub fn extent(r: &Run) -> Area {
    [r.x0, r.low, r.x1, r.high]
}

/// How far a text stands from a size, whatever its direction; 1 is the edge of "near": 3 letters beside it, or `high` above or
/// below it.
pub fn apart(o: &Spot, s: &Spot, high: f64) -> f64 {
    let em = o.r.size.max(s.r.size);
    if distance(o.at, s.at) > o.reach + s.reach + 3.0 * em {
        return f64::INFINITY;
    }
    let on = o.r.corners(0.0).map(|c| s.r.local(c));
    let [along, across] = space(box_of(&on), extent(s.r));
    along / (3.0 * em) + across / (high * em)
}

pub struct Around<'a> {
    spots: &'a [Spot<'a>],
    places: Near<usize>,
}

/// What stands around one size.
pub struct Callout {
    pub direct: BTreeSet<usize>,
    /// What goes on in its row or right below it, and what stands near a depth, a thread or an uncertain number of it.
    pub further: BTreeSet<usize>,
    /// There were too many to follow.
    pub crowd: bool,
}

impl<'a> Around<'a> {
    pub fn new(spots: &'a [Spot<'a>], mut places: Near<usize>) -> Self {
        for (i, s) in spots.iter().enumerate() {
            places.add(i, box_of(&s.r.corners(0.0)));
        }
        Self { spots, places }
    }

    /// The texts whose box touches that of this size, 3 letters around it.
    pub fn near(&self, s: &Spot, all: &Run) -> Vec<usize> {
        let mut here = self.places.within(box_of(&all.corners(3.0 * s.r.size)));
        here.retain(|n| self.spots[*n].item.is_none() || self.spots[*n].item != s.item);
        here
    }

    pub fn of(&self, s: &Spot) -> Callout {
        // The callout as far as it is known: its box grows.
        let mut all = s.r.clone();
        let em = s.r.size;
        let near = |n: &usize| apart(&self.spots[*n], s, 1.5) <= 1.0;
        let around = |all: &Run| {
            let here = self.near(s, all).into_iter();
            here.filter(|n| !self.spots[*n].away).collect::<Vec<_>>()
        };
        let mut order: Vec<usize> = around(&all).into_iter().filter(near).collect();
        let direct: BTreeSet<usize> = order.iter().copied().collect();
        let mut seen = direct.clone();
        let mut i = 0;
        let mut crowd = false;
        while let Some(n) = order.get(i) {
            i += 1;
            if seen.len() > 2 * MOST {
                crowd = true;
                break;
            }
            let o = &self.spots[*n];
            if o.r.same_way(s.r) {
                (all.x0, all.x1) = (all.x0.min(o.r.x0), all.x1.max(o.r.x1));
                (all.low, all.high) = (all.low.min(o.r.low), all.high.max(o.r.high));
            }
            let goes_on = |r: &Run| {
                let [beside, below] = space(extent(&all), extent(r));
                r.same_way(s.r)
                    && if below == 0.0 {
                        beside < ROW * em
                    } else {
                        beside == 0.0 && r.high < all.high && below < 1.5 * em
                    }
            };
            for m in around(&all) {
                let p = &self.spots[m];
                let belongs = (o.item.is_some() && apart(p, o, 1.5) <= 1.0) || goes_on(p.r);
                if belongs && seen.insert(m) {
                    order.push(m);
                }
            }
        }
        Callout {
            further: seen.difference(&direct).copied().collect(),
            direct,
            crowd,
        }
    }
}
