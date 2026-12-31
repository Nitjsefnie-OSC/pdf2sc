//! A number between two places that are equally long, on one straight line, when only one of them has a number: it fits both, so
//! its length does not say which one it belongs to (#78).
//! Provenance: port of `web/page/read-twin.js`, of this repository, which goes by the lines and the arrows alone; `is_next_door` is
//! original code.

use super::arrows::Arrow;
use super::assign::Done;
use super::geometry::{cross, dot, minus};
use super::join::{Drawn, Item};
use super::pairs::Pair;
use super::run::Run;
use super::scale::is_off;
use std::collections::HashSet;

/// Points: so far beside its line an arrow is still on it.
const SLIP: f64 = 0.7;
/// Points: so near to the middle of a place its number stands.
const MIDDLE: f64 = 0.5;

/// How far `o` is from `d` on the same straight line; `None` when it is not on it, or lies over it.
fn beside(d: &Pair, o: &Pair) -> Option<f64> {
    let ends = [o.p, o.q].map(|e| minus(e, d.p));
    if ends.iter().any(|e| cross(d.way, *e).abs() > SLIP) {
        return None;
    }
    let [a, b] = ends.map(|e| dot(d.way, e));
    let far = (a.min(b) - d.long).max(-a.max(b));
    (far > -SLIP).then_some(far)
}

/// Does the number stand in the middle of a place beside its own that is as long, and is it short enough for it? Only for
/// slashes: with them that place is not always found. Beside other arrows a number of a narrow place stands so too.
fn is_next_door(d: &Pair, run: &Run, arrows: &[Arrow]) -> bool {
    let to = minus(run.middle(), d.p);
    if d.row || !d.of.iter().all(|a| arrows[*a].slash) || cross(d.way, to).abs() > SLIP {
        return false;
    }
    let at = dot(d.way, to);
    let off = (at + d.long / 2.0).abs().min((at - 1.5 * d.long).abs());
    off < MIDDLE && run.x1 - run.x0 < d.long
}

/// Marks what was joined to one of two such places. A number in the gap of its line stands where only its own can stand.
pub fn twins(done: &mut Done, items: &[Item], drawn: &Drawn, per_point: f64) {
    let pairs = &drawn.pairs;
    let fits = |item: usize, p: usize| {
        let value = items[item].main.value;
        value.is_some_and(|v| !is_off(v, pairs[p].long, per_point))
    };
    let has: HashSet<usize> = done
        .iter()
        .filter_map(|(item, got)| got.place.pair.filter(|p| fits(*item, *p)))
        .collect();
    for (item, got) in done.iter_mut() {
        let Some(p) = got.place.pair.filter(|p| has.contains(p)) else {
            continue;
        };
        let d = &pairs[p];
        let mut free = (0..pairs.len()).filter(|o| !has.contains(o) && fits(*item, *o));
        let is_near = |o| beside(d, &pairs[o]).is_some_and(|far| far < 2.0 * d.long);
        got.twin = is_next_door(d, &items[*item].run, &drawn.arrows.all)
            || (d.gap.is_none() && free.any(is_near));
    }
}
