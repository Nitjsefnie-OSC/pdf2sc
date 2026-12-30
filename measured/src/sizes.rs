//! Each length as a number: what the lines measure, how far off that can be, and the neat number when there is one.
//! Provenance: original code. The rule for a neat number is that of docs/decisions/201-assumed.md: it lies within the error,
//! and its step is four times the error or more; when two neat numbers are possible, neither is taken.

use crate::neat::Grid;
use crate::score::{Term, best_alt, nearest};
use crate::{Of, Unit};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    pub of: Of,
    /// What the lines measure, in `unit`.
    pub measured: f64,
    /// One standard deviation of it.
    pub error: f64,
    /// The number that a designer would have written, when exactly one is near.
    pub neat: Option<f64>,
    pub unit: Unit,
}

const STEP_TO_ERROR: f64 = 4.0;
/// How far off a measured length can be, in standard deviations. It is made round only inside that, and a person sees it.
pub const WITHIN: f64 = 2.5;
/// A second neat number with this much of the likelihood of the first one is a rival.
const RIVAL: f64 = 0.3;

/// `round` is false for a part whose lengths are not round at this factor: then no number is called neat.
pub fn sizes(terms: &[Term], k: f64, grid: Grid, round: bool) -> Vec<Size> {
    let (one, unit) = (k * grid.mm(), grid.unit());
    terms
        .iter()
        .filter_map(|term| {
            let alt = best_alt(term, k, grid)?;
            let (measured, error) = (alt.long / one, term.err / one);
            let neat = nearest(alt.long, term.err, k, grid)
                .filter(|(tooth, other)| {
                    round
                        && tooth.step >= STEP_TO_ERROR * error
                        && (tooth.value - measured).abs() <= WITHIN * error
                        && *other < RIVAL * tooth.share
                })
                .map(|(tooth, _)| tooth.value);
            Some(Size {
                of: alt.of,
                measured,
                error,
                neat,
                unit,
            })
        })
        .collect()
}
