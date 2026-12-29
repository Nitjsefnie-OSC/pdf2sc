//! A sheet without any hidden line. Its maker left them out, so that none stands in a view says nothing. The built part may
//! then have hidden lines, but each has to lie where another view shows an edge or the side of a round: so every place that
//! the builder made has been seen somewhere. A sheet with hidden lines in one view has them all, and there this counts not.
//! Provenance: original code; plane geometry.

use super::explain::way;
use super::look::{Built, NEAR};
use super::page::{Line, near};
use super::sheet::{Lines, Sheet};
use super::sides::{place_on, runs};

pub const ASSUMED: &str =
    "the drawing shows no hidden lines, so what none of its views shows was taken as not there";

pub fn none(l: &Lines) -> bool {
    l.lines.is_empty() && l.arcs.is_empty()
}

/// Whether no view of the sheet has a hidden line.
pub fn bare(sheet: &Sheet) -> bool {
    sheet.views.iter().all(|v| none(&v.hidden))
}

/// Whether each hidden line of this view of the built part lies where another view has a line that is seen, or at a floor that the
/// person is asked about (`asked`, sheet.rs).
pub fn shown_elsewhere(view: usize, built: &[Built], asked: &[(usize, f64)]) -> bool {
    let part = &built[view];
    // Whether another view has a line or the side of a round at this place along the paper's k.
    let seen = |k: usize, on_page: f64| {
        let (axis, at) = place_on(&part.view, k, on_page);
        let others = built.iter().enumerate().filter(|(i, _)| *i != view);
        let is_asked = asked.iter().any(|f| f.0 == axis && near(f.1, at, NEAR));
        is_asked
            || others.into_iter().any(|(_, other)| {
                let ways = runs(other.view.role);
                (0..2).filter(|m| ways[*m].0 == axis).any(|m| {
                    let here = |on_page: f64| near(place_on(&other.view, m, on_page).1, at, NEAR);
                    let level = |l: &Line| near(l.0[m], l.1[m], 0.05) && here(l.0[m]);
                    let mut rounds = other.seen.arcs.iter().flat_map(|c| c.extremes());
                    other.seen.lines.iter().any(level) || rounds.any(|p| here(p[m]))
                })
            })
    };
    let shown = |line: &Line| match way(line.0, line.1) {
        Some(k) => seen(k, line.0[k]),
        // Aslant, as at the chamfer around a hole: both of its ends are at places that are seen.
        None => [line.0, line.1]
            .iter()
            .all(|p| (0..2).all(|k| seen(k, p[k]))),
    };
    part.hidden.arcs.is_empty() && part.hidden.lines.iter().all(shown)
}
