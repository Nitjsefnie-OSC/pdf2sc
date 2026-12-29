//! The zone numbers along the frame of a sheet, wherever that frame lies on the paper: 1, 2, 3, 4 in equal steps at one side, the
//! same row at the side across from it, and all other texts between the two.
//! Provenance: original code; the form is common practice on drawings.

use super::run::Run;
use crate::shapes::Point;
use std::collections::HashSet;

/// So many in one row, each one more than the one before, can be zones.
const LEAST: usize = 4;
/// More short numbers than this are no zones.
const MOST: usize = 400;

struct Number {
    run: usize,
    n: i32,
    at: Point,
    em: f64,
}

/// The longest row that begins with this number. `k`: 0 for a level one, 1 for an upright one.
fn row_from<'a>(first: &'a Number, numbers: &'a [Number], k: usize) -> Vec<&'a Number> {
    let mut row = vec![first];
    let (mut last, mut step) = (first, None::<f64>);
    let next = |last: &Number, step: Option<f64>| {
        numbers.iter().find(|o| {
            let far = o.at[k] - last.at[k];
            o.n == last.n + 1
                && (o.at[1 - k] - last.at[1 - k]).abs() < 0.3 * first.em
                && far.abs() > 3.0 * first.em
                && step.is_none_or(|s| (far - s).abs() < 0.08 * s.abs())
        })
    };
    while let Some(o) = next(last, step) {
        step.get_or_insert(o.at[k] - last.at[k]);
        row.push(o);
        last = o;
    }
    row
}

/// Does a 0 stand one step before this row?
fn follows_zero(first: &Number, row: &[&Number], numbers: &[Number], k: usize) -> bool {
    first.n == 1
        && numbers.iter().filter(|o| o.n == 0).any(|zero| {
            row_from(zero, numbers, k)
                .get(1)
                .is_some_and(|one| one.run == row[0].run)
        })
}

/// The numbers of such rows, level or upright, counted from either end. One row alone proves no frame: the sizes 0, 1, 2, 3, 4
/// along a plate that all begin at one edge stand like that too, and they stay sizes.
pub fn zones(runs: &[Run]) -> HashSet<usize> {
    let numbers: Vec<Number> = runs
        .iter()
        .enumerate()
        .filter(|(_, r)| r.text.len() <= 2 && r.text.bytes().all(|c| c.is_ascii_digit()))
        .filter_map(|(run, r)| {
            Some(Number {
                run,
                n: r.text.parse().ok()?,
                at: r.middle(),
                em: r.size,
            })
        })
        .collect();
    let mut out = HashSet::new();
    if numbers.len() > MOST {
        return out;
    }
    for k in [0, 1] {
        for first in &numbers {
            let row = row_from(first, &numbers, k);
            // No zone is 0, and sizes from one edge begin with it.
            if row.len() < LEAST || first.n == 0 || follows_zero(first, &row, &numbers, k) {
                continue;
            }
            let (side, em) = (first.at[1 - k], first.em);
            // The same number at the same place along the row, at this other side.
            let across = |one: &Number, other: f64| {
                numbers.iter().find(|o| {
                    o.n == one.n
                        && (o.at[k] - one.at[k]).abs() < 0.3 * em
                        && (o.at[1 - k] - other).abs() < 0.3 * em
                })
            };
            for start in numbers.iter().filter(|o| o.n == first.n) {
                let other = start.at[1 - k];
                if (other - side).abs() < 10.0 * em {
                    continue;
                }
                let pairs: Option<Vec<&Number>> =
                    row.iter().map(|one| across(one, other)).collect();
                let Some(pairs) = pairs else { continue };
                let (low, high) = (side.min(other) - em, side.max(other) + em);
                let is_inside = |r: &Run| (low..=high).contains(&r.middle()[1 - k]);
                if runs.iter().all(is_inside) {
                    out.extend(row.iter().chain(&pairs).map(|o| o.run));
                }
            }
        }
    }
    out
}
