//! The equal places of a view that a count such as `3X` can stand for (#91, #157): the ribs or the gaps between two lines across,
//! or the straight sides of the outline, such as the steps of stairs.
//! Provenance: original code; plane geometry.

use super::follows::{BESIDE, EQUAL};
use super::outer::Loop;
use super::page::{P, View, near};
use super::windows::crossings;

/// The places that a count is taken for.
pub struct Equal {
    pub places: Vec<[f64; 2]>,
    /// What they are, for the person.
    pub what: &'static str,
    /// The count fits other places as well.
    pub either: bool,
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

/// The straight sides of an outline that run along the paper's k, each from its low end to its high one.
fn level(of: &Loop, k: usize) -> Vec<[f64; 2]> {
    let all = of.corners();
    let side = |i: usize| {
        let (c, p, q) = (&all[i], all[i].at, all[(i + 1) % all.len()].at);
        let along = c.arc.is_none() && near(p[1 - k], q[1 - k], 0.05);
        along.then(|| [p[k].min(q[k]), p[k].max(q[k])])
    };
    (0..all.len()).filter_map(side).collect()
}

/// The places that `count` stands for at the length between these two ends, or how many there are when it does not fit. A rib or a
/// gap counts with those of its kind. When these are more or fewer, it counts as a straight side of the outline, with all that are
/// as long: a rib, a gap and a step beside each other are drawn alike there, and an upper and a lower side with the same ends are
/// one. None when it is neither, as from one hole to
/// another: then nothing says what else is so far apart.
pub fn equal(
    v: &View,
    of: &Loop,
    (k, ends): (usize, [f64; 2]),
    count: usize,
) -> Option<Result<Equal, usize>> {
    let far = ends[1] - ends[0];
    let is = |a: &[f64; 2], b: &[f64; 2]| near(a[0], b[0], EQUAL) && near(a[1], b[1], EQUAL);
    let mut straight = level(of, k);
    straight.retain(|e| near(e[1] - e[0], far, EQUAL));
    if !straight.iter().any(|e| is(e, &ends)) {
        straight.clear();
    }
    let sides = sides(v, k);
    let Some(kind) = solid(of, &sides, k, ends) else {
        let n = straight.len();
        let what = "places";
        let all = Equal {
            places: straight,
            what,
            either: false,
        };
        return (n > 0).then_some(if n == count { Ok(all) } else { Err(n) });
    };
    let mut once: Vec<[f64; 2]> = Vec::new();
    for e in straight {
        if !once.iter().any(|o| is(o, &e)) {
            once.push(e);
        }
    }
    let straight = once;
    let mut at: Vec<f64> = sides.iter().map(|s| s.0).collect();
    at.sort_by(f64::total_cmp);
    at.dedup_by(|a, b| near(*a, *b, EQUAL));
    let mut places = Vec::new();
    for (i, a) in at.iter().enumerate() {
        let others = at[i..].iter().filter(|b| near(**b - a, far, EQUAL));
        let like = |b: &&f64| solid(of, &sides, k, [*a, **b]) == Some(kind);
        places.extend(others.filter(like).map(|b| [*a, *b]));
    }
    let n = places.len();
    Some(if n == count {
        let same = |e: &[f64; 2]| places.iter().any(|p| is(p, e));
        let either = straight.len() == count && !straight.iter().all(same);
        Ok(Equal {
            places,
            what: "places",
            either,
        })
    } else if straight.len() == count {
        let what = "straight sides of the outline";
        Ok(Equal {
            places: straight,
            what,
            either: false,
        })
    } else {
        Err(n)
    })
}
