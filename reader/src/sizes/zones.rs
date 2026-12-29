//! The zone numbers along the frame of a sheet, wherever that frame lies on the paper: 1, 2, 3, 4 in equal steps.
//! Provenance: original code; the zones are those of ISO 5457 and ASME Y14.1 as sheets show them.

use super::run::Run;
use crate::shapes::Point;
use std::collections::HashSet;

/// So many in one row, each one more than the one before, are no sizes.
const LEAST: usize = 4;

/// The numbers of such rows, level or upright, counted from either end. A size that stands at a line of its own is found all
/// the same (places.rs).
pub fn zones(runs: &[Run]) -> HashSet<usize> {
    let numbers: Vec<(usize, i32, Point, f64)> = runs
        .iter()
        .enumerate()
        .filter(|(_, r)| r.text.len() <= 2 && r.text.bytes().all(|c| c.is_ascii_digit()))
        .filter_map(|(i, r)| Some((i, r.text.parse().ok()?, r.middle(), r.size)))
        .collect();
    let mut out = HashSet::new();
    for k in [0, 1] {
        // The one with this number in the row through p, at this step from it.
        let next = |n: i32, p: Point, em: f64, step: Option<f64>| {
            numbers.iter().find(|(_, m, q, _)| {
                let far = q[k] - p[k];
                *m == n
                    && (q[1 - k] - p[1 - k]).abs() < 0.3 * em
                    && far.abs() > 3.0 * em
                    && step.is_none_or(|s| (far - s).abs() < 0.08 * s.abs())
            })
        };
        for (first, n, from, em) in &numbers {
            let (mut row, mut at, mut step) = (vec![*first], *from, None);
            while let Some((i, _, p, _)) = next(n + row.len() as i32, at, *em, step) {
                step.get_or_insert(p[k] - at[k]);
                row.push(*i);
                at = *p;
            }
            if row.len() >= LEAST {
                out.extend(row);
            }
        }
    }
    out
}
