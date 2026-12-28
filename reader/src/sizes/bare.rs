//! Dimension lines that got no number: it is missing there, or could not be read. The person is told of each.
//! Provenance: port of `web/page/read-bare.js`, of this repository. It goes by the arrows and by the places of the texts alone.

use super::assign::Done;
use super::geometry::along;
use super::ground::Ground;
use super::join::{Drawn, Item};
use super::leaders::leaders_of;
use super::pairs::{Open, Pair};
use super::run::Run;
use crate::shapes::Point;
use std::collections::{HashMap, HashSet};

fn is_beside(r: &Run, p: Point, more: f64) -> bool {
    let [x, y] = r.local(p);
    x > r.x0 - more && x < r.x1 + more && y > r.low - more && y < r.high + more
}

struct Page<'a> {
    runs: &'a [Run],
    items: &'a [Item],
    drawn: &'a Drawn,
    ground: &'a Ground,
    done: &'a Done,
    /// The arrows that lead to a size.
    taken: HashSet<usize>,
    /// How high most texts are.
    em: f64,
}

impl Page<'_> {
    /// Does an arrow have a number, or lead to a text?
    fn says(&self, arrow: usize) -> bool {
        let arrows = &self.drawn.arrows;
        self.taken.contains(&arrow)
            || leaders_of(self.ground, &arrows.ends, &arrows.all[arrow])
                .iter()
                .filter_map(|path| path.last())
                .any(|end| self.runs.iter().any(|r| is_beside(r, *end, 1.1 * r.size)))
    }

    /// Is a line with a gap, in which no text was found, a dimension line without its number? Two arrows that point away from
    /// each other can also be two leaders, or stand beside two narrow places. When both arrows say something, only a gap as large as
    /// a number in the middle of the line counts, without a number over the line.
    fn is_empty(&self, o: &Open) -> bool {
        if !o.of.iter().all(|a| self.says(*a)) {
            return true;
        }
        let [from, to] = o.gap;
        (from + to - o.long).abs() < self.em
            && to - from < 7.0 * self.em
            && !self.done.keys().map(|i| &self.items[*i].run).any(|r| {
                let on = |s: f64| along(o.p, o.way, s * o.long);
                [0.25, 0.5, 0.75]
                    .iter()
                    .any(|s| is_beside(r, on(*s), r.size))
            })
    }
}

/// The two ends of each. A line between two sizes of a chain is one too. It is left out only when all that stands in its gap is the
/// number of a narrow place beside it (`not`), without a doubt: then the gap is no gap.
pub fn bare_lines(
    runs: &[Run],
    items: &[Item],
    drawn: &Drawn,
    ground: &Ground,
    done: &Done,
) -> Vec<[Point; 2]> {
    let used: HashSet<usize> = done.values().filter_map(|g| g.place.pair).collect();
    let clear: HashMap<usize, usize> = done
        .iter()
        .filter(|(_, g)| !g.moved)
        .filter_map(|(i, g)| Some((items[*i].id, g.place.pair?)))
        .collect();
    let is_explained = |d: &Pair| {
        let other = |r: &usize| clear.get(r).is_some_and(|p| d.not.contains(p));
        d.gap.is_some() && !d.not.is_empty() && d.texts.iter().all(other)
    };
    let is_bare =
        |(i, d): &(usize, &Pair)| (d.inside || d.alone) && !used.contains(i) && !is_explained(d);
    let of_leader = |g: &super::assign::Got| Some(drawn.leaders[g.place.leader?].arrow);
    let of_pair = |g: &super::assign::Got| Some(drawn.pairs[g.place.pair?].of);
    let mut sizes: Vec<f64> = runs.iter().map(|r| r.size).collect();
    sizes.sort_by(f64::total_cmp);
    let page = Page {
        runs,
        items,
        drawn,
        ground,
        done,
        taken: done
            .values()
            .filter_map(of_leader)
            .chain(done.values().filter_map(of_pair).flatten())
            .collect(),
        em: sizes.get(sizes.len() / 2).copied().unwrap_or(0.0),
    };
    let pairs = drawn.pairs.iter().enumerate().filter(is_bare);
    let open = drawn.open.iter().filter(|o| page.is_empty(o));
    pairs
        .map(|(_, d)| [d.p, d.q])
        .chain(open.map(|o| [o.p, along(o.p, o.way, o.long)]))
        .collect()
}
