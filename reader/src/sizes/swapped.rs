//! Two numbers at rounds that could change places: each fits the round of the other as well, because the two differ by less than the
//! reader lets pass. Then the lengths do not say which one is right, and only how near they stand does (#78).
//! Provenance: original code; it goes by the places and the scores of the assignment alone.

use super::assign::{Done, Got, Key, key};
use super::doubt::Doubt;
use super::join::{Candidate, Drawn, Item};
use super::scale::is_off;
use crate::shapes::distance;
use std::collections::HashMap;

/// So much worse both together may stand after the change: more is seen at once to be wrong.
const WORSE: f64 = 1.5;
/// Points: two circles that are one.
const ONE: f64 = 0.05;

/// The pairs of numbers that could change places: by their items. Only at rounds: a length stands at its own line, and none of
/// a million sizes on made-up sheets stood at that of its neighbour for this cause (tests/sure).
pub fn swapped(
    done: &Done,
    items: &[Item],
    list: &[Candidate],
    drawn: &Drawn,
    per_point: f64,
) -> Vec<[usize; 2]> {
    let mut ways: HashMap<(usize, Key), f64> = HashMap::new();
    for c in list {
        let best = ways
            .entry((c.item, key(drawn, &c.place)))
            .or_insert(c.score);
        *best = best.min(c.score);
    }
    let all: Vec<_> = done
        .iter()
        .filter(|(_, got)| got.place.circle.is_some())
        .filter_map(|(i, got)| {
            let main = &items[*i].main;
            let value = main.value?;
            let long = drawn.length_of(main.sort, &got.place);
            (!is_off(value, long, per_point)).then_some((*i, got.place, value, long))
        })
        .collect();
    let mut out = Vec::new();
    for (n, (i, at, value, long)) in all.iter().enumerate() {
        for (j, there, other, far) in &all[n + 1..] {
            let same_sort = items[*i].main.sort == items[*j].main.sort;
            let either = !is_off(*value, *far, per_point) && !is_off(*other, *long, per_point);
            if !same_sort || !either || (value - other).abs() < 1e-9 {
                continue;
            }
            let score = |item: usize, k: Key| ways.get(&(item, k)).copied();
            let [mine, its] = [at, there].map(|p| key(drawn, p));
            let now = score(*i, mine).zip(score(*j, its));
            let then = score(*i, its).zip(score(*j, mine));
            let near = now
                .zip(then)
                .is_some_and(|(now, then)| then.0 + then.1 - now.0 - now.1 < WORSE);
            if near {
                out.push([*i, *j]);
            }
        }
    }
    out
}

/// Two numbers that are not the same stand at one round, as in one callout, and it is as large as either of them says: one of them
/// belongs to another round.
pub fn at_one_round(items: &mut [Item], got: &[Option<Got>], drawn: &Drawn, per_point: f64) {
    let circle_of = |i: usize| {
        let place = got[i].as_ref()?.place;
        let (circle, value) = (&drawn.circles[place.circle?], items[i].main.value?);
        let long = drawn.length_of(items[i].main.sort, &place);
        (!is_off(value, long, per_point)).then_some((i, circle, value, items[i].main.sort))
    };
    let all: Vec<_> = (0..items.len().min(got.len()))
        .filter_map(circle_of)
        .collect();
    let mut both = Vec::new();
    for (n, (i, a, value, sort)) in all.iter().enumerate() {
        for (j, b, other, its) in &all[n + 1..] {
            let one = distance(a.centre, b.centre) < ONE && (a.radius - b.radius).abs() < ONE;
            if one && sort == its && (value - other).abs() > 1e-9 {
                both.extend([(*i, *j), (*j, *i)]);
            }
        }
    }
    for (i, other) in both {
        let text = items[other].main.text.clone();
        items[i].main.doubt(Doubt::Swapped(text));
    }
}
