//! How unlikely it is by chance that the lengths are as round as they are, at one factor and in one way of writing.
//! Provenance: original code. A likelihood ratio: the lengths of a designer who takes numbers from the combs of `neat`, against
//! lengths that lie anywhere. Its mean is 1 for a length that lies anywhere, so a sum of logarithms far above 0 is no chance.

use crate::Of;
use crate::neat::{Grid, MOST_STEPS, NOT_NEAT, NOT_PLAIN};

/// One thing that the designer gave a size: the length of one of `alts`. An edge can be placed from any other edge of its
/// view, and nobody says from which, so each way counts with the same share.
#[derive(Clone, Debug)]
pub struct Term {
    pub alts: Vec<Alt>,
    /// One standard deviation of a length, in mm of the paper.
    pub err: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Alt {
    /// In mm of the paper, across the page: a length that runs up is divided by the stretch before.
    pub long: f64,
    pub of: Of,
}

/// A neat number near a length.
#[derive(Clone, Copy, Debug)]
pub struct Tooth {
    pub value: f64,
    /// The coarsest step that has it.
    pub step: f64,
    /// How much of the likelihood it carries.
    pub share: f64,
}

const ROOT_2_PI: f64 = 2.506_628_274_631;
const NARROW: f64 = 0.6;
/// A number is on a comb when it is this many errors from a tooth, or nearer. A comb with a finer step tells nothing.
const ON: f64 = 2.5;

/// How plain the numbers are at this factor: the sum over all terms of the logarithm of the plainness of the coarsest comb
/// that the length is on, and no comb counts for more than whole mm do: ten times each length is plain too, and that says
/// nothing. A comb that is too fine for the error counts as if the length were on it: nothing says that it is not.
pub fn plainness(terms: &[Term], k: f64, grid: Grid) -> f64 {
    let one = k * grid.mm();
    let of = |long: f64, err: f64| -> f64 {
        let (value, sigma) = (long / one, err / one);
        let on = |step: f64| {
            let count = (value / step).round();
            step < ON * sigma || (count >= 1.0 && (value - count * step).abs() <= ON * sigma)
        };
        let combs = grid
            .classes()
            .iter()
            .filter(|c| value <= c.step * MOST_STEPS && on(c.step));
        combs
            .map(|c| c.plain.min(grid.plain_cap()))
            .fold(NOT_PLAIN, f64::max)
    };
    let plainest = |t: &Term| t.alts.iter().map(|a| of(a.long, t.err)).reduce(f64::max);
    terms.iter().filter_map(plainest).map(f64::ln).sum()
}

/// The error that is told is a guess, and a real one is often larger: two bells, one twice as wide.
fn bell(z: f64) -> f64 {
    NARROW * (-0.5 * z * z).exp() + (1.0 - NARROW) / 2.0 * (-0.125 * z * z).exp()
}

/// Calls `tooth` for the nearest number of each comb that the error can tell from its neighbours, and returns how many
/// times likelier the length is from a designer than from chance.
fn teeth(long: f64, err: f64, k: f64, grid: Grid, mut tooth: impl FnMut(Tooth)) -> f64 {
    let one = k * grid.mm();
    let (value, sigma) = (long / one, err / one);
    let mut sum = NOT_NEAT;
    for class in grid.classes() {
        if value > class.step * MOST_STEPS {
            continue;
        }
        if class.step < ON * sigma {
            // Too fine to tell: every length is on it.
            sum += class.weight;
            continue;
        }
        let count = (value / class.step).round();
        if count < 1.0 {
            continue;
        }
        let (z, apart) = ((value - count * class.step) / sigma, class.step / sigma);
        if z.abs() > 8.0 {
            continue;
        }
        let height = class.weight * class.step / (sigma * ROOT_2_PI);
        // The teeth beside the nearest one count too where the error reaches them, so that a comb that is barely told
        // counts as much as one that is not told at all.
        let beside = if apart < 12.0 {
            bell(z + apart) + bell(z - apart)
        } else {
            0.0
        };
        sum += height * (bell(z) + beside);
        tooth(Tooth {
            value: count * class.step,
            step: class.step,
            share: height * bell(z),
        });
    }
    sum
}

/// How many times likelier this length is from a designer than from chance.
pub fn like(long: f64, err: f64, k: f64, grid: Grid) -> f64 {
    teeth(long, err, k, grid, |_| {})
}

/// The neat number that carries most, and the share of the best other number.
pub fn nearest(long: f64, err: f64, k: f64, grid: Grid) -> Option<(Tooth, f64)> {
    let mut found: Vec<Tooth> = Vec::new();
    teeth(long, err, k, grid, |t| {
        match found.iter_mut().find(|f| (f.value - t.value).abs() < 1e-9) {
            Some(f) => {
                f.share += t.share;
                f.step = f.step.max(t.step);
            }
            None => found.push(t),
        }
    });
    found.sort_by(|a, b| b.share.total_cmp(&a.share));
    let best = *found.first()?;
    Some((best, found.get(1).map_or(0.0, |t| t.share)))
}

/// The alternative of a term that is likeliest at this factor.
pub fn best_alt(term: &Term, k: f64, grid: Grid) -> Option<Alt> {
    term.alts
        .iter()
        .map(|a| (like(a.long, term.err, k, grid), a))
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, a)| *a)
}

/// The sum over all terms of the logarithm of how much likelier they are from a designer than from chance.
pub fn evidence(terms: &[Term], k: f64, grid: Grid) -> f64 {
    terms
        .iter()
        .filter(|t| !t.alts.is_empty())
        .map(|t| {
            let sum: f64 = t.alts.iter().map(|a| like(a.long, t.err, k, grid)).sum();
            (sum / t.alts.len() as f64).ln()
        })
        .sum()
}

/// The factor near `k` at which the lengths fit their neat numbers best, by least squares. `k` itself when nothing is neat.
pub fn refine(terms: &[Term], k: f64, grid: Grid) -> f64 {
    let mut at = k;
    for _ in 0..2 {
        let (mut above, mut below) = (0.0, 0.0);
        for term in terms {
            let Some(alt) = best_alt(term, at, grid) else {
                continue;
            };
            let Some((tooth, _)) = nearest(alt.long, term.err, at, grid) else {
                continue;
            };
            let real = tooth.value * grid.mm();
            if (alt.long - at * real).abs() > 3.0 * term.err {
                continue;
            }
            let weight = 1.0 / (term.err * term.err);
            above += weight * alt.long * real;
            below += weight * real * real;
        }
        if below <= 0.0 {
            return k;
        }
        at = above / below;
    }
    at
}
