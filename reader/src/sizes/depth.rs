//! A depth with a dimension line of its own, as in a section (#94): ↧.12 beside two arrows is the length between them, with its
//! value and its limits. A depth in the callout of a hole stays a note of that hole. Which of the two it is follows from the
//! places alone: no callout above or before it, and a line that no other number has.
//! Provenance: port of `web/page/read-depth.js`, of this repository.

use super::Unit;
use super::assign::{Done, assign, key};
use super::ground::Ground;
use super::join::{Drawn, Item, above, candidates};
use super::pattern::patterns;
use super::places::free_of;
use super::reading::{About, Sort};
use super::run::Run;
use super::words::read_run;

patterns! {
    SIGN = new(r"^↧ ?");
}

/// So near it stands at the line; farther away the length has to fit too, as for the title block.
const CLOSE: f64 = 0.6;
const SAID: &str =
    "A depth (↧) with a dimension line of its own: it is read as the length of that line.";

/// Does a callout go on in this text: does another one stand right above it, or before it in its row?
fn goes_on(i: usize, items: &[Item], up: &[Option<usize>]) -> bool {
    let r = &items[i].run;
    up[i].is_some()
        || items.iter().enumerate().any(|(k, o)| {
            let o = &o.run;
            let gap = r.x0 - o.x1;
            k != i
                && o.same_way(r)
                && o.high.min(r.high) > o.low.max(r.low)
                && gap > -0.3 * r.size
                && gap < 4.0 * r.size
        })
}

/// Changes those of the items that are such a depth into lengths, and gives each its line in `done`.
pub fn depths_at_lines(
    items: &mut [Item],
    unit: Option<Unit>,
    drawn: &Drawn,
    ground: &Ground,
    done: &mut Done,
    per_point: Option<f64>,
) {
    // ↧12 ±0.1 in one text is no note that the reader knows: it has no value yet.
    let is_deep = |i: &Item| {
        let is_note = i.main.sort == Sort::Note(About::Depth) || i.main.value.is_none();
        i.more.is_empty() && is_note && SIGN.is(&i.run.text)
    };
    let deep: Vec<usize> = (0..items.len()).filter(|i| is_deep(&items[*i])).collect();
    if deep.is_empty() {
        return;
    }
    let runs: Vec<&Run> = items.iter().map(|i| &i.run).collect();
    let up = above(&runs);
    let mut tries: Vec<Item> = Vec::new();
    let mut of = Vec::new();
    for i in deep.into_iter().filter(|i| !goes_on(*i, items, &up)) {
        let run = &items[i].run;
        let text = SIGN.without(&run.text);
        let reads = read_run(
            &Run {
                text,
                ..run.clone()
            },
            unit,
        );
        let Some(item) = Item::of(items[i].id, run.clone(), reads) else {
            continue;
        };
        let main = &item.main;
        let whole = item.more.is_empty() && main.sort == Sort::Length && !main.loose;
        if whole && main.value.is_some() {
            tries.push(item);
            of.push(i);
        }
    }
    // What was not read can have its line already, with a worse mark because it was not read: that line is free for it.
    let before = done.iter().filter(|(i, _)| !of.contains(i));
    let before: Vec<_> = before.map(|(_, got)| key(drawn, &got.place)).collect();
    let free = free_of(&drawn.pairs, done);
    let own: Vec<usize> = of.iter().filter_map(|i| done.get(i)?.place.pair).collect();
    let mut list = candidates(&tries, Some(&[]), drawn, ground).list;
    list.retain(|c| {
        let Some(pair) = c.place.pair.filter(|_| c.place.circle.is_none()) else {
            return false;
        };
        let known = per_point.zip(tries[c.item].main.value);
        let fits = known
            .is_some_and(|(s, v)| (drawn.pairs[pair].long * s - v).abs() < (0.02 * v).max(1.5 * s));
        (free.contains(&pair) || own.contains(&pair))
            && (c.score < CLOSE || (c.score < 1.0 && fits))
    });
    for (n, got) in assign(&tries, &list, drawn, per_point, &before) {
        let item = &mut items[of[n]];
        item.main = tries[n].main.clone();
        item.main.told.push(SAID.into());
        done.insert(of[n], got);
    }
}
