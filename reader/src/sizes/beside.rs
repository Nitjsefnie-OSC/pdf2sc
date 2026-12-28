//! What stands beside a size as a text of its own. The rule: EVERY text near a size that was not taken in full makes that size
//! doubtful, whatever its words are.
//! Provenance: port of `apart`, `further` and the doubts of `beside` in `web/page/read-beside.js`, of this repository.

use super::areas::Why;
use super::doubt::Doubt;
use super::geometry::{Area, box_of};
use super::ground::Ground;
use super::join::Item;
use super::near::Near;
use super::run::Run;
use crate::Comment;
use crate::shapes::{Point, distance};
use std::collections::BTreeSet;

/// So many texts are named at one size.
const MOST: usize = 6;
/// Letters between two texts that go on in one row.
const ROW: f64 = 1.8;
const SHOWN: usize = 120;

/// A text around the sizes. `item`: when it is one of the items itself.
struct Spot<'a> {
    r: &'a Run,
    at: Point,
    reach: f64,
    /// It belongs to no callout: a text of the title block, a table, the edge or the scale.
    away: bool,
    item: Option<usize>,
    /// Near a size it is a doubt; else only what stands near it is asked about.
    asks: bool,
}

fn spot<'a>(r: &'a Run, away: bool, item: Option<usize>, asks: bool) -> Spot<'a> {
    Spot {
        r,
        at: r.middle(),
        reach: (r.x1 - r.x0).hypot(r.high - r.low) / 2.0,
        away,
        item,
        asks,
    }
}

/// The free space between two boxes [x0, low, x1, high], along the letters and across them.
fn space(a: Area, b: Area) -> [f64; 2] {
    [0, 1].map(|i| (a[i] - b[i + 2]).max(b[i] - a[i + 2]).max(0.0))
}

fn extent(r: &Run) -> Area {
    [r.x0, r.low, r.x1, r.high]
}

/// How far a text stands from a size, whatever its direction; 1 is the edge of "near": 3 letters beside it, or `high` above or
/// below it.
fn apart(o: &Spot, s: &Spot, high: f64) -> f64 {
    let em = o.r.size.max(s.r.size);
    if distance(o.at, s.at) > o.reach + s.reach + 3.0 * em {
        return f64::INFINITY;
    }
    let on = o.r.corners(0.0).map(|c| s.r.local(c));
    let [along, across] = space(box_of(&on), extent(s.r));
    along / (3.0 * em) + across / (high * em)
}

fn shown(text: &str) -> String {
    let own: String = text.chars().take(SHOWN).collect();
    let more = if text.chars().count() > SHOWN {
        "..."
    } else {
        ""
    };
    let clear = own.chars().map(|c| {
        if super::letters::strange(&c.to_string()) {
            '?'
        } else {
            c
        }
    });
    clear.chain(more.chars()).collect()
}

/// All that a run holds.
pub fn text_of(r: &Run) -> String {
    let mut out = r.text.clone();
    for limit in r.limits.iter().flatten() {
        out.push(' ');
        out.push_str(limit);
    }
    out
}

struct Around<'a> {
    spots: Vec<Spot<'a>>,
    places: Near<usize>,
}

impl Around<'_> {
    /// What stands near this size, and what goes on in the row of its callout or right below it: what stands near a depth, a
    /// thread or an uncertain number that is itself near the size. `None`: too many to follow.
    fn of(&self, s: &Spot) -> Option<BTreeSet<usize>> {
        // The callout as far as it is known: its box grows.
        let mut all = s.r.clone();
        let em = s.r.size;
        let around = |all: &Run| {
            let here = self.places.within(box_of(&all.corners(3.0 * em)));
            here.into_iter()
                .filter(|n| self.spots[*n].item.is_none() || self.spots[*n].item != s.item)
                .collect::<Vec<_>>()
        };
        let near = |n: &usize| apart(&self.spots[*n], s, 1.5) <= 1.0;
        let mut order: Vec<usize> = around(&all).into_iter().filter(near).collect();
        let mut seen: BTreeSet<usize> = order.iter().copied().collect();
        let mut i = 0;
        while let Some(n) = order.get(i) {
            i += 1;
            if seen.len() > 2 * MOST {
                return None;
            }
            let o = &self.spots[*n];
            if o.away {
                continue;
            }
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
                if !p.away && belongs && seen.insert(m) {
                    order.push(m);
                }
            }
        }
        Some(seen)
    }
}

/// `stray`: is this item no certain size, so that it can say something about another one? `others`: why a run is no size.
pub fn beside(
    items: &mut [Item],
    stray: &[bool],
    runs: &[Run],
    others: &[Option<Why>],
    comments: &[Comment],
    ground: &Ground,
) {
    let mut spots = Vec::new();
    for (r, why) in runs.iter().zip(others) {
        let away = matches!(why, Some(Why::Title | Why::Table | Why::Zone | Why::Scale));
        if why.is_some_and(|w| !matches!(w, Why::Second | Why::Frame)) {
            spots.push(spot(r, away, None, true));
        }
    }
    let own: Vec<Item> = items.to_vec();
    for (i, item) in own.iter().enumerate() {
        // A thread or another note of the callout that is there more often than once: is this size there as often?
        let asks = stray[i] || item.main.count > 1;
        if stray[i] || !item.main.is_size() {
            spots.push(spot(&item.run, false, Some(i), asks));
        }
    }
    let mut places = Near::new(&ground.work);
    for (i, s) in spots.iter().enumerate() {
        places.add(i, box_of(&s.r.corners(0.0)));
    }
    let around = Around { spots, places };
    let framed = |(r, why): (&'_ Run, &Option<Why>)| {
        let f = r.frame.clone().filter(|_| *why == Some(Why::Frame))?;
        Some(Run {
            x0: f.x0(),
            x1: f.x1(),
            low: f.low,
            high: f.high,
            ..r.clone()
        })
    };
    let frames: Vec<Run> = runs.iter().zip(others).filter_map(framed).collect();
    for (i, item) in items
        .iter_mut()
        .enumerate()
        .filter(|(_, i)| i.main.is_size())
    {
        let run = own[i].run.clone();
        let s = spot(&run, false, Some(i), false);
        match around.of(&s) {
            None => item.main.doubt(Doubt::Crowd),
            Some(near) => {
                let near = near.into_iter().map(|n| &around.spots[n]);
                for o in near.filter(|o| o.asks).take(MOST) {
                    item.main.doubt(Doubt::Near(shown(&text_of(o.r))));
                }
            }
        }
        // A tolerance frame hangs below its size, or stands behind it, up to as far away as any other text.
        let is_near = |f: &Run| apart(&spot(f, false, None, true), &s, 1.6) <= 1.0;
        if frames.iter().any(is_near) {
            item.main.doubt(Doubt::Frame);
        }
        for c in comments {
            let on = c.corners.map(|p| run.local(p));
            let [along, across] = space(box_of(&on), extent(&run));
            if along / (3.0 * run.size) + across / (1.5 * run.size) <= 1.0 {
                item.main.doubt(Doubt::Comment(shown(&c.text)));
            }
        }
        // A text that may be a hidden one makes the size that it is in doubtful.
        for t in run.from.iter().map(|t| &ground.texts[*t]) {
            if t.unsure {
                item.main.doubt(Doubt::Hidden(shown(&t.text)));
            }
        }
    }
}
