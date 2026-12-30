//! From what the lines measure to the things that a designer gave a size, and the caps on a hostile sheet.
//! Provenance: original code.

use crate::find::Refused;
use crate::neat::mm;
use crate::score::{Alt, Term};
use crate::{Lines, Of, Sheet, Way};

/// More would be no drawing of one part.
pub const MOST_PLACES: usize = 60;
pub const MOST_THINGS: usize = 400;
/// All places, rounds and lengths together: each of them is looked at with each factor that is tried.
pub const MOST_ALL: usize = 2000;
/// The largest sheet is 1189 mm long; with a print that doubles it, nothing on a page is longer.
pub const LONGEST: f64 = 2500.0;
/// A factor between paper and part beyond this, or below one through this, belongs to no drawing.
const FARTHEST: f64 = 1e4;
/// An edge is placed from one of the two ends of its view or from one of its two nearest neighbours.
const NEIGHBOURS: usize = 2;

pub fn check(lines: &Lines, sheet: &Sheet) -> Result<(), Refused> {
    let things = lines.edges.len() + lines.rounds.len() + lines.lone.len() + lines.same.len();
    if things > MOST_THINGS || lines.edges.iter().any(|e| e.at.len() > MOST_PLACES) {
        return Err(Refused::TooMuch);
    }
    let in_edges: usize = lines.edges.iter().map(|e| e.at.len()).sum();
    if in_edges + things - lines.edges.len() > MOST_ALL {
        return Err(Refused::TooMuch);
    }
    let places = lines.edges.iter().flat_map(|e| e.at.iter().copied());
    let rounds = lines.rounds.iter().flat_map(|r| [r.wide, r.high]);
    let lone = lines.lone.iter().map(|l| l.long);
    let same = lines.same.iter().flatten().copied();
    let sizes = rounds.chain(lone).chain(same);
    let good_place = |x: f64| x.is_finite() && x.abs() <= LONGEST;
    let good_size = |x: f64| x.is_finite() && 0.0 < x && x <= LONGEST;
    if !places.clone().all(good_place) || !sizes.clone().all(good_size) {
        return Err(Refused::NoNumber);
    }
    if !(lines.error.is_finite() && 0.0 < lines.error && lines.error <= 5.0) {
        return Err(Refused::NoError);
    }
    let good_factor = |k: f64| (1.0 / FARTHEST..=FARTHEST).contains(&k);
    let sides = sheet.paper.iter().chain(&sheet.frame).flatten();
    if !sheet.scale.is_none_or(good_factor) || !sides.copied().all(good_size) {
        return Err(Refused::BadTitle);
    }
    let good_known = |k: crate::Known| {
        good_size(k.long) && k.is > 0.0 && good_factor(k.long / (k.is * mm(k.unit)))
    };
    if !sheet.known.is_none_or(good_known) {
        return Err(Refused::BadKnown);
    }
    Ok(())
}

/// `stretch`: how much longer the page shows a length that runs up than one that runs across. `only`: the things that run
/// this way, to look at each way alone.
pub fn terms(lines: &Lines, stretch: f64, only: Option<Way>) -> Vec<Term> {
    let wanted = |way: Way| only.is_none_or(|o| o == way);
    let across = |long: f64, way: Way| if way == Way::Up { long / stretch } else { long };
    let pair = lines.error * std::f64::consts::SQRT_2;
    let mut all = Vec::new();
    for (group, edges) in lines.edges.iter().enumerate() {
        if !wanted(edges.way) {
            continue;
        }
        for to in 1..edges.at.len() {
            let mut others: Vec<usize> = (0..edges.at.len()).filter(|&i| i != to).collect();
            others.sort_by(|&a, &b| {
                (edges.at[a] - edges.at[to])
                    .abs()
                    .total_cmp(&(edges.at[b] - edges.at[to]).abs())
            });
            let ends = [0, edges.at.len() - 1];
            let alts: Vec<Alt> = others
                .iter()
                .enumerate()
                .filter(|&(nth, i)| nth < NEIGHBOURS || ends.contains(i))
                .map(|(_, &from)| (from, (edges.at[to] - edges.at[from]).abs()))
                .filter(|&(_, long)| long > 3.0 * pair)
                .map(|(from, long)| Alt {
                    long: across(long, edges.way),
                    of: Of::Edge { group, from, to },
                })
                .collect();
            if !alts.is_empty() {
                all.push(Term { alts, err: pair });
            }
        }
    }
    // Rounds that are as large are one thing: a designer gives them one size, "4X".
    let mut seen: Vec<(f64, bool)> = Vec::new();
    for (i, round) in lines.rounds.iter().enumerate() {
        let part = if round.arc { 0.5 } else { 1.0 };
        let long = match only {
            None => (round.wide + round.high / stretch) / 2.0,
            Some(Way::Up) => round.high,
            Some(_) => round.wide,
        };
        if seen
            .iter()
            .any(|&(other, arc)| arc == round.arc && (other - long).abs() <= 2.5 * pair)
        {
            continue;
        }
        seen.push((long, round.arc));
        all.push(Term {
            alts: vec![Alt {
                long: long * part,
                of: Of::Round(i),
            }],
            err: pair * part,
        });
    }
    for (i, lone) in lines.lone.iter().enumerate() {
        if wanted(lone.way) {
            all.push(Term {
                alts: vec![Alt {
                    long: across(lone.long, lone.way),
                    of: Of::Lone(i),
                }],
                err: pair,
            });
        }
    }
    all
}
