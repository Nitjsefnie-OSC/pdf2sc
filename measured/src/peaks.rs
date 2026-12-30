//! The factors at which the lengths are round: all of them, the best first, in mm, in fractions and in decimals of an inch.
//! Provenance: original code. A factor is tried only when it makes one of the three longest lengths a neat number: at the true
//! factor the longest lengths are the ones that are surely told from their neighbours. Then least squares over all lengths.

use crate::neat::{GRIDS, Grid, MOST_STEPS};
use crate::score::{Term, evidence, refine};

/// A factor is mm of the paper for one mm of the part: from 1:25 to 25:1, which holds the usual scales with a print that
/// doubles or halves them.
pub const LEAST: f64 = 0.04;
pub const MOST: f64 = 25.0;

const ANCHORS: usize = 3;
const QUICK_TERMS: usize = 6;
const KEPT_QUICK: usize = 240;
const KEPT: usize = 40;
/// A hostile sheet cannot make the search long.
const MOST_TRIED: usize = 60_000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Peak {
    pub k: f64,
    pub grid: Grid,
    /// `score::evidence` there.
    pub e: f64,
}

/// Two factors that the lengths cannot tell apart.
pub fn same(a: f64, b: f64, tol: f64) -> bool {
    (a / b - 1.0).abs() <= tol
}

/// How near two factors have to be to be one, for these lengths.
pub fn tolerance(terms: &[Term]) -> f64 {
    let finest = terms
        .iter()
        .filter_map(|t| longest(t).map(|long| t.err / long))
        .fold(f64::INFINITY, f64::min);
    if finest.is_finite() {
        (3.0 * finest).max(5e-4)
    } else {
        5e-4
    }
}

fn longest(term: &Term) -> Option<f64> {
    term.alts.iter().map(|a| a.long).reduce(f64::max)
}

pub fn search(terms: &[Term]) -> Vec<Peak> {
    let mut by_length: Vec<&Term> = terms.iter().filter(|t| longest(t).is_some()).collect();
    by_length.sort_by(|a, b| {
        longest(b)
            .unwrap_or(0.0)
            .total_cmp(&longest(a).unwrap_or(0.0))
    });
    let quick: Vec<Term> = by_length
        .iter()
        .take(QUICK_TERMS)
        .map(|t| (*t).clone())
        .collect();
    let tol = tolerance(terms);
    let mut peaks = Vec::new();
    for grid in GRIDS {
        let mut tried = candidates(&by_length, grid);
        tried.sort_by(f64::total_cmp);
        tried.dedup_by(|a, b| same(*a, *b, 1e-6));
        let mut first: Vec<Peak> = tried.iter().map(|&k| peak(&quick, k, grid)).collect();
        first.sort_by(|a, b| b.e.total_cmp(&a.e));
        first.truncate(KEPT_QUICK);
        let mut full: Vec<Peak> = first.iter().map(|p| peak(terms, p.k, grid)).collect();
        full.sort_by(|a, b| b.e.total_cmp(&a.e));
        full.truncate(KEPT);
        for p in full {
            let k = refine(terms, p.k, grid);
            let better = peak(terms, k, grid);
            peaks.push(if better.e >= p.e { better } else { p });
        }
    }
    peaks.sort_by(|a, b| b.e.total_cmp(&a.e));
    let mut kept: Vec<Peak> = Vec::new();
    for p in peaks {
        if !kept.iter().any(|q| q.grid == p.grid && same(q.k, p.k, tol)) {
            kept.push(p);
        }
    }
    kept
}

fn peak(terms: &[Term], k: f64, grid: Grid) -> Peak {
    Peak {
        k,
        grid,
        e: evidence(terms, k, grid),
    }
}

/// Each factor that makes one of the longest lengths a neat number that its error can tell from the next one.
fn candidates(by_length: &[&Term], grid: Grid) -> Vec<f64> {
    let mut all = Vec::new();
    let mut anchors: Vec<(f64, f64)> = Vec::new();
    for term in by_length {
        let Some(long) = longest(term) else { continue };
        if anchors.iter().any(|a| (a.0 - long).abs() < 1e-9) {
            continue;
        }
        anchors.push((long, term.err));
        if anchors.len() == ANCHORS {
            break;
        }
    }
    let one = grid.mm();
    for (long, err) in anchors {
        for class in grid.classes() {
            let most = (long / (LEAST * one))
                .min(class.step * MOST_STEPS)
                .min(long * class.step / (2.5 * err));
            let least = long / (MOST * one);
            let mut count = (least / class.step).ceil().max(1.0);
            while count * class.step <= most && all.len() < MOST_TRIED {
                all.push(long / (count * class.step * one));
                count += 1.0;
            }
        }
    }
    all
}
