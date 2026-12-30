//! A page that is longer one way than the other, as from a scanner that pulls the paper unevenly.
//! Provenance: original code. Witnesses: a circle that is higher than wide, a length that two views show, and lengths that
//! are round at one factor across and at a slightly other one up.

use crate::paper::{PAPERS, Print, from_frame, print_kind};
use crate::peaks::{Peak, search};
use crate::terms::terms;
use crate::{Lines, Sheet, Way};

/// More than this is no scanner: the lengths that run up are then another matter, and nothing is taken.
pub const LIMIT: f64 = 0.06;
/// Less than this is not told from none.
const LEAST: f64 = 0.002;
/// A stretch is one more number that is fitted, so it has to make the lengths this much likelier (in logarithm) than none.
const GAIN: f64 = 8.0;
const TRIED: usize = 4;
/// Circles witness that a page is level when three of their errors are no more than this.
const SEEN_WITHIN: f64 = 0.01;
/// A frame witnesses it when its sides are known this well: it is taken as level up to that, and two of its three errors
/// more can hide in the scan, which together stay under 1 in 100.
const LEVEL_WITHIN: f64 = 0.0068;

/// How much longer the page shows a length that runs up than one that runs across, and whether that is clear. Also the
/// factors at which the lengths are round with it. `plain`: those without a stretch.
pub fn find(lines: &Lines, sheet: &Sheet, plain: Vec<Peak>) -> (f64, bool, Vec<Peak>) {
    let none = plain.first().map_or(f64::NEG_INFINITY, |p| p.e);
    let mut tried: Vec<(f64, bool)> = Vec::new();
    let level = level(lines, sheet);
    if let Some((ratio, err)) = by_rounds(lines)
        && (ratio - 1.0).abs() <= LIMIT
        && (ratio - 1.0).abs() > (3.0 * err).max(LEAST)
    {
        tried.push((ratio, true));
    }
    let ways = if level { Vec::new() } else { by_ways(lines) };
    for ratio in ways {
        if tried.len() < TRIED && !tried.iter().any(|t| (t.0 / ratio - 1.0).abs() < LEAST) {
            tried.push((ratio, false));
        }
    }
    let saw = tried.iter().find(|t| t.1).map(|t| t.0);
    let mut best = (1.0, none, plain);
    let mut second = f64::NEG_INFINITY;
    for (ratio, seen) in tried {
        let peaks = search(&terms(lines, ratio, None));
        let e = peaks.first().map_or(f64::NEG_INFINITY, |p| p.e);
        // A circle that is seen to be higher than wide needs no gain: it is a witness of its own.
        let counted = if seen { e } else { e - GAIN };
        if counted > best.1 {
            second = second.max(best.1);
            best = (ratio, counted, peaks);
        } else {
            second = second.max(counted);
        }
    }
    // Circles that are seen to be higher than wide, and lengths that are rounder without that: not clear.
    let unheard = saw.is_some_and(|ratio| ratio != best.0);
    let clear = !unheard && (best.1 - second >= GAIN / 2.0 || !second.is_finite());
    (best.0, clear, best.2)
}

/// Whether something on the sheet can show a stretch of 1 in 100: a circle, a length in two views, or the usual frame of
/// a paper, each when it is large enough for the error of the sheet. Without one, a size that is typed says how long the
/// lines across are, or those up, and not both; and the frame of a small page on a coarse scan fits with a stretch too.
pub fn witnessed(lines: &Lines, sheet: &Sheet, by_frame: bool) -> bool {
    let fine = frame_tol(lines, sheet) <= LEVEL_WITHIN;
    // The frame that named the factor was taken as level; for a typed size it has to be a usual one to count.
    by_rounds(lines).is_some_and(|(_, err)| 3.0 * err <= SEEN_WITHIN)
        || (fine && (by_frame || usual(lines, sheet)))
}

/// How far a side of the frame can be off, as a part of it: three errors and what margins differ by.
fn frame_tol(lines: &Lines, sheet: &Sheet) -> f64 {
    sheet.frame.map_or(0.0, |f| {
        2e-3 + 3.0 * lines.error * std::f64::consts::SQRT_2 / f[0].min(f[1])
    })
}

/// A frame that is the usual one of a paper as it stands says that nothing is stretched.
fn level(lines: &Lines, sheet: &Sheet) -> bool {
    let tol = frame_tol(lines, sheet);
    sheet
        .frame
        .is_some_and(|f| !from_frame(f, sheet.paper, 1.0, tol).is_empty())
}

/// The same, for a witness: the frame of a paper in a usual print that fills the page. Among all papers at any print, a
/// frame that is stretched is too often near the frame of another one. So the page has to have the shape of a paper too.
fn usual(lines: &Lines, sheet: &Sheet) -> bool {
    let tol = frame_tol(lines, sheet);
    let shape = |[wide, high]: [f64; 2]| wide.max(high) / wide.min(high);
    let paper = sheet.paper.is_some_and(|page| {
        let like =
            |p: &crate::paper::Paper| (shape(page) / shape([p.wide, p.high]) - 1.0).abs() <= tol;
        PAPERS.iter().any(like)
    });
    paper
        && sheet.frame.is_some_and(|f| {
            let all = from_frame(f, sheet.paper, 1.0, tol);
            all.iter()
                .any(|p| p.fills && print_kind(p.print, tol) != Print::Odd)
        })
}

/// From circles and from lengths that two views show: the ratio and its error.
fn by_rounds(lines: &Lines) -> Option<(f64, f64)> {
    let circles = lines
        .rounds
        .iter()
        .filter(|r| !r.arc)
        .map(|r| [r.wide, r.high]);
    let (mut sum, mut weights) = (0.0, 0.0);
    for [across, up] in circles.chain(lines.same.iter().copied()) {
        let err = 2.0 * lines.error / across.min(up);
        let weight = 1.0 / (err * err);
        sum += weight * up / across;
        weights += weight;
    }
    (weights > 0.0).then(|| (sum / weights, (1.0 / weights).sqrt()))
}

/// From the lengths of each way alone: the ratios of a factor that is good up to one that is good across.
fn by_ways(lines: &Lines) -> Vec<f64> {
    let across = search(&terms(lines, 1.0, Some(Way::Across)));
    let up = search(&terms(lines, 1.0, Some(Way::Up)));
    let mut all: Vec<(f64, f64)> = Vec::new();
    for a in across.iter().take(3) {
        for u in up.iter().filter(|u| u.grid == a.grid).take(6) {
            let ratio = u.k / a.k;
            if (ratio - 1.0).abs() <= LIMIT && (ratio - 1.0).abs() > LEAST {
                all.push((ratio, a.e + u.e));
            }
        }
    }
    all.sort_by(|a, b| b.1.total_cmp(&a.1));
    all.into_iter().map(|a| a.0).collect()
}
