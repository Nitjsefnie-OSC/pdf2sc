//! A line that a file draws twice at one place is one line (#201). Some programs paint each edge once for each of its two faces, and
//! then a round with a size would have an equal one without a size at the same place.
//! Provenance: original code.

use super::page::{Arc, Group, Line, P};
use std::collections::BTreeSet;

/// Points: how finely places are told apart. Two paintings of one line have the same numbers in the file.
const GRID: f64 = 1e-3;

fn cell(v: f64) -> i64 {
    (v / GRID).round() as i64
}

fn spot(p: P) -> [i64; 2] {
    p.map(cell)
}

/// Keeps the first of the lines and arcs that lie at one place, whichever way they were drawn.
pub fn once(group: &mut Group) {
    let mut seen = BTreeSet::new();
    group.lines.retain(|(a, b): &Line| {
        let (a, b) = (spot(*a), spot(*b));
        seen.insert((a.min(b), a.max(b)))
    });
    let mut seen = BTreeSet::new();
    group.arcs.retain(|a: &Arc| {
        // A whole circle has no ends: it is the same one wherever it begins.
        let ends = if a.whole() {
            Default::default()
        } else {
            a.ends().map(spot)
        };
        seen.insert((spot(a.centre), cell(a.radius), ends))
    });
    for (id, arc) in group.arcs.iter_mut().enumerate() {
        arc.id = id;
    }
}
