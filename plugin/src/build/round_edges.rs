//! A round edge that is seen from its side is one straight line on paper, and many programs write it as the steps of the round (#367):
//! a row of short pieces, each touching the next. Such a row is one line again, so that it counts as one and ends where the edge ends.
//! Nothing is lost by it: a place in the row at which anything else ends stays an end.
//! Provenance: original code; plane geometry.

use super::page::{Arc, Group, Line, P, dist};
use std::collections::BTreeMap;

/// Points: one piece ends where the next one begins, as in strokes.rs.
const MEET: f64 = 0.05;
/// Points: how far a place of the row may be beside the line from its first end to its last.
const OFF: f64 = 0.03;
/// So many pieces are the steps of a round. A side in two or three pieces has them for a reason, and stays.
const LEAST: usize = 6;
/// So many ends at one place are looked at. Steps shorter than `MEET` are a few; a place with more is no edge.
const CROWD: usize = 64;

/// Which lines and arcs end at a place, by cells as wide as `MEET`.
struct Ends(BTreeMap<[i64; 2], Vec<(P, usize)>>);

impl Ends {
    fn cell(p: P) -> [i64; 2] {
        p.map(|v| (v / MEET).floor() as i64)
    }

    fn new(group: &Group) -> Self {
        let mut out = Ends(BTreeMap::new());
        let lines = group.lines.iter().map(|l| [l.0, l.1]);
        let arcs = group.arcs.iter().filter(|c| !c.whole()).map(Arc::ends);
        for (i, ends) in lines.chain(arcs).enumerate() {
            for p in ends {
                out.0.entry(Self::cell(p)).or_default().push((p, i));
            }
        }
        out
    }

    /// The others that end here, the nearest first. None when they are a crowd.
    fn others(&self, p: P, mine: usize) -> Option<Vec<usize>> {
        let [x, y] = Self::cell(p);
        let near = |v: i64| [v.saturating_sub(1), v, v.saturating_add(1)];
        let cells = near(x).into_iter().flat_map(|x| near(y).map(|y| [x, y]));
        let here = cells.filter_map(|c| self.0.get(&c)).flatten();
        let others = here.map(|(q, i)| (dist(p, *q), *i));
        let others = others.filter(|(far, i)| *i != mine && *far < MEET);
        let mut out: Vec<(f64, usize)> = others.take(CROWD).collect();
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        (out.len() < CROWD).then(|| out.into_iter().map(|o| o.1).collect())
    }
}

/// How far a place is beside the straight line through two others.
fn beside(p: P, (a, b): Line) -> f64 {
    let long = dist(a, b).max(1e-9);
    ((b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])).abs() / long
}

/// The pieces that a row goes on with from this end of its first piece, and the places between them.
fn follow(lines: &[Line], ends: &Ends, first: usize, from: P, gone: &[bool]) -> Vec<(usize, P)> {
    let (a, b) = lines[first];
    let back = if dist(a, from) < dist(b, from) { b } else { a };
    let along = |p: &P| beside(*p, (back, from)) < OFF;
    let mut out: Vec<(usize, P)> = Vec::new();
    let (mut at, mut mine) = (from, first);
    // What is not on the line ends the row, such as a side that begins here.
    while let Some(here) = ends.others(at, mine) {
        let on = |i: &usize| lines.get(*i).is_some_and(|l| along(&l.0) && along(&l.1));
        if !here.iter().all(on) {
            break;
        }
        let far = |i: &usize| {
            let (a, b) = lines[*i];
            if dist(a, at) < dist(b, at) { b } else { a }
        };
        let goes_on = |i: &usize| !gone[*i] && dist(back, far(i)) > dist(back, at);
        let Some(next) = here.into_iter().find(goes_on) else {
            break;
        };
        (at, mine) = (far(&next), next);
        out.push((next, at));
    }
    out
}

/// Makes one line of each row of `LEAST` pieces or more.
pub fn whole_edges(group: &mut Group) {
    let lines = &group.lines;
    if lines.len() < LEAST {
        return;
    }
    let ends = Ends::new(group);
    let mut gone = vec![false; lines.len()];
    let mut out: Vec<Option<Line>> = lines.iter().copied().map(Some).collect();
    // The longest piece says best which way a row runs.
    let mut order: Vec<usize> = (0..lines.len()).collect();
    order.sort_by(|a, b| dist(lines[*b].0, lines[*b].1).total_cmp(&dist(lines[*a].0, lines[*a].1)));
    for i in order {
        if gone[i] {
            continue;
        }
        let (a, b) = lines[i];
        let [here, there] = [a, b].map(|p| follow(lines, &ends, i, p, &gone));
        if here.len() + there.len() + 1 < LEAST {
            continue;
        }
        let whole = (
            here.last().map_or(a, |l| l.1),
            there.last().map_or(b, |l| l.1),
        );
        if here.iter().chain(&there).any(|l| beside(l.1, whole) > OFF) {
            continue;
        }
        for (k, _) in here.into_iter().chain(there) {
            gone[k] = true;
            out[k] = None;
        }
        out[i] = Some(whole);
    }
    group.lines = out.into_iter().flatten().collect();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An edge from a to b as the steps of a round with so many of them.
    fn steps(a: P, b: P, n: usize) -> Vec<Line> {
        let share = |i: usize| (1.0 - (std::f64::consts::PI * i as f64 / n as f64).cos()) / 2.0;
        let at = |i: usize| [0, 1].map(|k| a[k] + (b[k] - a[k]) * share(i));
        (0..n).map(|i| (at(i), at(i + 1))).collect()
    }

    fn whole(lines: Vec<Line>) -> Vec<Line> {
        let mut group = Group {
            lines,
            ..Group::default()
        };
        whole_edges(&mut group);
        group.lines
    }

    fn is(l: Line, a: P, b: P) -> bool {
        let same = |p: P, q: P| dist(p, q) < 1e-6;
        same(l.0, a) && same(l.1, b) || same(l.0, b) && same(l.1, a)
    }

    const A: P = [100.0, 50.0];
    const B: P = [100.0, 150.0];

    #[test]
    fn the_steps_of_a_round_from_its_side_are_one_line() {
        for n in [LEAST, 24, 200] {
            let all = whole(steps(A, B, n));
            assert!(all.len() == 1 && is(all[0], A, B), "{n}: {all:?}");
        }
        let slanted = whole(steps(A, [160.0, 90.0], 90));
        assert!(slanted.len() == 1 && is(slanted[0], A, [160.0, 90.0]));
    }

    #[test]
    fn where_something_else_ends_the_line_ends_too() {
        let mut lines = [steps(A, B, 20), steps(B, [100.0, 190.0], 20)].concat();
        lines.push((B, [160.0, 150.0]));
        let all = whole(lines);
        assert_eq!(all.len(), 3, "{all:?}");
        assert!(all.iter().any(|l| is(*l, A, B)));
    }

    #[test]
    fn a_curve_a_corner_and_a_side_in_a_few_pieces_stay() {
        let round = |i: usize| (i as f64 * 0.05).sin_cos();
        let at = |i: usize| [300.0 + 40.0 * round(i).1, 300.0 + 40.0 * round(i).0];
        let curve: Vec<Line> = (0..40).map(|i| (at(i), at(i + 1))).collect();
        assert_eq!(whole(curve.clone()), curve);
        let few = steps(A, B, LEAST - 1);
        assert_eq!(whole(few.clone()), few);
        let corner = [steps(A, B, 9), steps(B, [180.0, 150.0], 9)].concat();
        assert_eq!(whole(corner).len(), 2);
    }

    /// Dashes have gaps, and a row that is drawn there and back is two lines, each as long as the edge.
    #[test]
    fn dashes_stay_and_both_halves_of_a_round_are_the_edge() {
        let dash = |i: usize| {
            (
                [100.0 + 6.0 * i as f64, 50.0],
                [104.0 + 6.0 * i as f64, 50.0],
            )
        };
        let dashes: Vec<Line> = (0..20).map(dash).collect();
        assert_eq!(whole(dashes.clone()), dashes);
        let both = whole([steps(A, B, 30), steps(B, A, 30)].concat());
        assert!(both.iter().all(|l| is(*l, A, B)), "{both:?}");
    }
}
