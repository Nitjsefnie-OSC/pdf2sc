//! No two witnesses name the factor: one is taken all the same, for a part whose sizes are all marked, and it stays in doubt.
//! The stated scale goes first, then lengths that are round at one factor only, then the paper as it is, 1:1.
//! Provenance: original code. Decision: docs/decisions/143-measured.md.

use crate::decide::{Decided, LESS_PLAIN, Seen};
use crate::find::{By, Doubt};
use crate::neat::Grid;
use crate::paper::{Print, print_kind};
use crate::peaks::{Peak, same};
use crate::score::{Term, evidence};
use crate::{Sheet, Unit};

/// The scales that drawings have.
const SCALES: [f64; 11] = [0.05, 0.1, 0.2, 0.25, 0.5, 1.0, 2.0, 4.0, 5.0, 10.0, 20.0];

pub fn alone(
    terms: &[Term],
    found: &[Seen],
    peaks: &[Peak],
    sheet: &Sheet,
    tol: f64,
    stretch: f64,
) -> Decided {
    let mut doubts = vec![if sheet.scale.is_none() {
        Doubt::ScaleNotNamed
    } else {
        Doubt::NoFrame
    }];
    let plainest = found
        .iter()
        .map(|f| f.plain)
        .fold(f64::NEG_INFINITY, f64::max);
    let mut rivals: Vec<Seen> = found
        .iter()
        .copied()
        .filter(|f| f.plain > plainest - LESS_PLAIN)
        .collect();
    // The usual first: the unit of the sheet, a print as drawn before one that fits the page, a usual scale.
    let rank = |s: &Seen| -> (u8, u8) {
        let p = &s.peak;
        let unit = u8::from(sheet.unit.is_none_or(|u| u == p.grid.unit()));
        let print = match sheet.scale {
            Some(scale) => match print_kind(p.k / scale, tol) {
                Print::One => 3,
                Print::Fit => 2,
                Print::Step => 1,
                Print::Odd => 0,
            },
            None if same(p.k, 1.0, tol) => 3,
            None if SCALES.iter().any(|&s| same(p.k, s, tol)) => 2,
            None if print_kind(p.k, tol) == Print::Fit => 1,
            None => 0,
        };
        (unit, print)
    };
    rivals.sort_by(|a, b| {
        rank(b)
            .cmp(&rank(a))
            .then(b.plain.total_cmp(&a.plain))
            .then(b.peak.e.total_cmp(&a.peak.e))
    });
    // Nothing names a scale, and the lengths are round at several factors: none of these is better than the paper as it is.
    let unclear = sheet.scale.is_none()
        && rivals.len() > 1
        && rivals.first().is_some_and(|s| !same(s.peak.k, 1.0, tol));
    let first = rivals.first().filter(|_| !unclear);
    let Some(taken) = first.map(|s| s.peak) else {
        doubts.push(if unclear {
            Doubt::DoubleOrHalf
        } else {
            Doubt::NotRound
        });
        // The scale of the title block, or 1:1 in mm.
        let k = sheet.scale.unwrap_or(1.0);
        let grid = if sheet.unit == Some(Unit::Inch) {
            Grid::Fraction
        } else {
            Grid::Mm
        };
        let guess = Peak {
            k,
            grid,
            e: evidence(terms, k, grid),
        };
        let others = if unclear {
            rivals.iter().map(|s| s.peak).collect()
        } else {
            peaks.iter().copied().take(3).collect()
        };
        return Decided {
            taken: guess,
            others,
            doubts,
            by: By::Nothing,
            print: None,
            paper: None,
            round: false,
            stretch,
        };
    };
    let others: Vec<Peak> = rivals[1..].iter().map(|s| s.peak).collect();
    if !others.is_empty() {
        doubts.push(Doubt::DoubleOrHalf);
    }
    let mut decided = Decided {
        taken,
        others,
        doubts,
        by: By::Nothing,
        print: None,
        paper: None,
        round: true,
        stretch,
    };
    // For the trial, and off: with a stated scale, exactly one rival is a print as drawn or one that fits the page.
    if sheet.trust_fit
        && let Some(scale) = sheet.scale
    {
        let fits = |s: &&Seen| {
            let kind = print_kind(s.peak.k / scale, tol);
            matches!(kind, Print::One | Print::Fit)
                && sheet.unit.is_none_or(|u| u == s.peak.grid.unit())
        };
        let fitting: Vec<&Seen> = rivals.iter().filter(fits).collect();
        if let [one] = fitting[..] {
            decided.others.retain(|p| *p != one.peak);
            if one.peak != decided.taken {
                decided.others.insert(0, decided.taken);
                decided.taken = one.peak;
            }
            decided.doubts.clear();
            decided.by = By::Fit;
            decided.print = Some(one.peak.k / scale);
        }
    }
    decided
}
