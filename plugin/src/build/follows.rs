//! Places that have no size of their own and follow from what else the sheet says: a length with a count holds for the equal
//! one beside it (#91), CENTERED puts a slot about the middle of its view (#92), and a round at the outer end of the part
//! has its middle one radius from there (#93). Each is used only where a place lacks a size, and told. When the sheet does
//! not say it in one way, the place stays a question that names the word or the count.
//! Provenance: original code; plane geometry. The lines of the page only say which places are meant, never how far apart.

use super::num::Num;
use super::outer::Loop;
use super::page::{P, View, near};
use super::places::Solver;
use super::sides::runs;
use super::windows::crossings;
use super::{Given, Res, Stop, stop};
use crate::file::Kind;

pub const COUNT: &str = "a size that counts more or fewer equal places than the view shows";
pub const MIDDLE: &str =
    "a size that is CENTERED, and the drawing does not show about which middle";

/// Points: two lengths on the page that are equal, also when the places of the file are rounded.
const EQUAL: f64 = 0.3;
/// Points: how far the middle of something centered may be from that of its view.
const EVEN: f64 = 0.2;
/// Points: just beside a line.
const BESIDE: f64 = 0.5;
/// mm: what the numbers of a sheet are rounded.
const SLIP: f64 = 0.03;

/// The length, its view, the paper's way that it runs along, and its two ends there from low to high.
struct Long {
    view: usize,
    k: usize,
    ends: [f64; 2],
}

fn long(solver: &Solver, given: &Given) -> Option<Long> {
    let (Kind::Length, &[p, q]) = (given.kind, given.points.as_slice()) else {
        return None;
    };
    let k = usize::from(!near(p[1], q[1], EQUAL));
    Some(Long {
        view: solver.view_of(p, q, k)?,
        k,
        ends: [p[k].min(q[k]), p[k].max(q[k])],
    })
}

/// From where to where a view goes along the paper's k.
fn reach(v: &View, k: usize) -> [f64; 2] {
    [[v.x0, v.x1], [v.y0, v.y1]][k]
}

/// Leaves the reason at each of these places that has no size.
fn doubt(solver: &mut Solver, view: usize, k: usize, ends: [f64; 2], why: &Stop) {
    for e in ends {
        if solver.place(view, k, e).is_err() {
            let (axis, along) = solver.on(view, k, e);
            solver.doubts.push((axis, along, why.clone()));
        }
    }
}

/// So far from the low end of the page to the high one, with the sign of the axis.
fn step(solver: &mut Solver, view: usize, k: usize, [a, b]: [f64; 2], by: &Num) {
    let (axis, from) = solver.on(view, k, a);
    let (_, to) = solver.on(view, k, b);
    let sign = runs(solver.views[view].role)[k].1;
    solver.step(axis, from, to, by.times(sign));
}

fn centered(solver: &mut Solver, told: &mut Vec<String>) -> Res<()> {
    let sizes = solver.sizes;
    for s in sizes.iter().filter(|s| s.centered.is_some()) {
        let Some(Long { view, k, ends }) = long(solver, s) else {
            continue;
        };
        let v = &solver.views[view];
        let whole = reach(v, k);
        let even = near((ends[0] + ends[1]) / 2.0, (whole[0] + whole[1]) / 2.0, EVEN);
        let place = |at: f64| solver.place(view, k, at).map(|p| p.1);
        let total = place(whole[1]).and_then(|b| Ok(b.sub(&place(whole[0])?)));
        let (true, Ok(total)) = (even, total) else {
            let word = s.centered.as_deref().unwrap_or_default();
            let about = format!("\"{word}\" beside {} in {}", s.name(), v.called());
            doubt(solver, view, k, ends, &stop(MIDDLE, &about));
            continue;
        };
        if let (Ok(a), Ok(b), Ok(low), Ok(high)) = (
            place(ends[0]),
            place(ends[1]),
            place(whole[0]),
            place(whole[1]),
        ) {
            // The word is not needed; but it must not say something else.
            let off = a.add(&b).sub(&low).sub(&high).times(0.5);
            if off.value.abs() > SLIP {
                return Err(super::places::apart(&off));
            }
            continue;
        }
        let total = total.times(runs(v.role)[k].1);
        let beside = total.sub(&s.num()).times(0.5);
        told.push(format!(
            "{} is CENTERED: it lies evenly about the middle of {}",
            s.name(),
            v.called()
        ));
        step(solver, view, k, [whole[0], ends[0]], &beside);
        solver.solve()?;
    }
    Ok(())
}

/// The straight lines of a view across the paper's k: where each stands, and from where to where it runs.
fn sides(v: &View, k: usize) -> Vec<(f64, [f64; 2])> {
    let level = |l: &&(P, P)| near(l.0[k], l.1[k], 0.05);
    let run = |(a, b): &(P, P)| {
        let [p, q] = [a[1 - k], b[1 - k]];
        (a[k], [p.min(q), p.max(q)])
    };
    v.lines.iter().filter(level).map(run).collect()
}

/// Whether there is the part between two places of a view and none beside them (Some(true)), or a gap with the part on both
/// sides (Some(false)). None for anything else, such as the lines that lie inside of an outline: these can be anything.
fn solid(of: &Loop, sides: &[(f64, [f64; 2])], k: usize, [a, b]: [f64; 2]) -> Option<bool> {
    let at = |e: f64| sides.iter().filter(move |s| near(s.0, e, EQUAL));
    let shared = at(a).flat_map(|s| at(b).map(move |t| [s.1[0].max(t.1[0]), s.1[1].min(t.1[1])]));
    let [low, high] = shared.max_by(|s, t| (s[1] - s[0]).total_cmp(&(t[1] - t[0])))?;
    if high - low < BESIDE {
        return None;
    }
    let all = crossings(of, 1 - k, (low + high) / 2.0);
    let inside = |v: f64| all.iter().filter(|c| **c < v).count() % 2 == 1;
    let clear = !all.iter().any(|c| a + BESIDE < *c && *c < b - BESIDE);
    let within = inside((a + b) / 2.0);
    let beside = [inside(a - BESIDE), inside(b + BESIDE)];
    (clear && beside == [!within; 2]).then_some(within)
}

fn counted(solver: &mut Solver, loops: &[Loop], told: &mut Vec<String>) -> Res<()> {
    let sizes = solver.sizes;
    for s in sizes.iter().filter(|s| s.count > 1) {
        let Some(Long { view, k, ends }) = long(solver, s) else {
            continue;
        };
        let v = &solver.views[view];
        let sides = sides(v, k);
        let Some(kind) = solid(&loops[view], &sides, k, ends) else {
            continue; // as from one hole to another: nothing says what else is so far apart
        };
        let mut places: Vec<f64> = sides.iter().map(|s| s.0).collect();
        places.sort_by(f64::total_cmp);
        places.dedup_by(|a, b| near(*a, *b, EQUAL));
        let mut equal: Vec<[f64; 2]> = Vec::new();
        for (i, a) in places.iter().enumerate() {
            let far = |b: &&f64| near(**b - a, ends[1] - ends[0], EQUAL);
            let like = |b: &&f64| solid(&loops[view], &sides, k, [*a, **b]) == Some(kind);
            equal.extend(
                places[i..]
                    .iter()
                    .filter(far)
                    .filter(like)
                    .map(|b| [*a, *b]),
            );
        }
        // With one end known the other one follows; with none it stays without a size.
        let known = |e: f64| solver.place(view, k, e).is_ok();
        let half = |e: &&[f64; 2]| known(e[0]) != known(e[1]);
        let open: Vec<[f64; 2]> = equal.iter().filter(half).copied().collect();
        if open.is_empty() {
            continue;
        }
        if equal.len() != s.count as usize {
            let about = format!(
                "{}: {} times, and {} in {}",
                s.name(),
                s.count,
                equal.len(),
                v.called()
            );
            for e in open {
                doubt(solver, view, k, e, &stop(COUNT, &about));
            }
            continue;
        }
        told.push(format!(
            "{} counts for {} equal places of {}, because {}X stands beside it",
            s.name(),
            s.count,
            v.called(),
            s.count
        ));
        for e in open {
            step(solver, view, k, e, &s.num());
        }
        solver.solve()?;
    }
    Ok(())
}

/// A round whose outermost place is the outer end of the part.
fn at_the_end(solver: &mut Solver, told: &mut Vec<String>) -> Res<()> {
    for i in 0..solver.radii.len() {
        let (view, round) = solver.radii[i].clone();
        let (v, c) = (&solver.views[view], round.arc);
        if c.whole() {
            continue;
        }
        for (k, sign) in [(0, -1.0), (0, 1.0), (1, -1.0), (1, 1.0)] {
            let end = reach(v, k)[usize::from(sign > 0.0)];
            let top = c.centre[k] + sign * c.radius;
            let touches = near(top, end, EQUAL)
                && c.extremes()
                    .iter()
                    .any(|p| near(p[k], top, 0.01) && near(p[1 - k], c.centre[1 - k], 0.01));
            // With a flat place at the same height nobody knows which of the two the size is for.
            let flat = v.lines.iter().flat_map(|l| [l.0, l.1]);
            let alone = flat.into_iter().all(|p| !near(p[k], end, BESIDE));
            let (axis, middle) = solver.on(view, k, c.centre[k]);
            let (_, outer) = solver.on(view, k, end);
            if !touches
                || !alone
                || solver.known(axis, middle).is_some()
                || solver.known(axis, outer).is_none()
            {
                continue;
            }
            told.push(format!(
                "the middle of the round in {} lies one radius, {{{}}}, from the outer end of the part that it touches",
                v.called(),
                solver.sizes[round.given].size
            ));
            let way = if middle > outer { 1.0 } else { -1.0 };
            solver.step(axis, outer, middle, round.radius.times(way));
            solver.solve()?;
        }
    }
    Ok(())
}

/// Finds the places that follow. In what comes back stands how.
pub fn follow(solver: &mut Solver, loops: &[Loop]) -> Res<Vec<String>> {
    let mut told = Vec::new();
    loop {
        // One of them can give the other what it needs.
        let before = told.len();
        solver.doubts.clear();
        centered(solver, &mut told)?;
        counted(solver, loops, &mut told)?;
        at_the_end(solver, &mut told)?;
        if told.len() == before {
            return Ok(told);
        }
    }
}
