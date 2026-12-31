//! The turns of a thread that are drawn one by one (#367). Half of a turn is seen from the side, and it goes on by half of the pitch while
//! it runs across: along the axis by the cosine of its height, as each helix does. Nothing else on a drawing does so many times side by
//! side: hatching is straight, and a groove or a step stands square to the axis. They are no edges, and the part is that without them, as with
//! a thread that is drawn in the usual short way. What they are is not forgotten: the group says how many lines they were.
//! Provenance: original code; school geometry of a helix.

use super::page::{Group, P, dist, near};
use super::strokes::{MEET, Nodes};
use std::collections::BTreeMap;
use std::f64::consts::PI;

/// Points: a longer piece is no step of a curve.
const LONG: f64 = 8.0;
/// So many pieces at least are a curve, and so many equal curves are the turns of a thread.
const PIECES: usize = 6;
const TURNS: usize = 4;
/// Points: how far a place may be off, in a good PDF.
const OFF: f64 = 0.15;
/// The ends of what is no piece of a curve, such as a long edge: it is never taken out.
const NO_PIECE: [usize; 2] = [usize::MAX; 2];
/// Points: how far a curve may run back and still go on.
const BACK: f64 = 0.05;
/// Points: a stretch that rises by less is flat.
const LEVEL: f64 = 0.01;
/// Points: turns closer than this are not told apart from each other.
const CLOSE: f64 = 0.5;

/// One curve from end to end: its places as [along, across], across growing, and its pieces.
struct Run {
    at: Vec<P>,
    /// The numbers of its places.
    by: Vec<usize>,
    /// The way of the axis on the paper: 0 for x.
    axis: usize,
}

impl Run {
    fn across(&self) -> [f64; 2] {
        [self.at[0][1], self.at[self.at.len() - 1][1]]
    }

    /// How far along the axis it is at this height, between its ends.
    fn along(&self, across: f64) -> f64 {
        let i = self.at.partition_point(|p| p[1] < across);
        let i = i.clamp(1, self.at.len() - 1);
        let (p, q) = (self.at[i - 1], self.at[i]);
        let share = (across - p[1]) / (q[1] - p[1]).max(1e-9);
        p[0] + (q[0] - p[0]) * share.clamp(0.0, 1.0)
    }

    /// Whether it is half of a turn with this pitch: it goes on by the cosine of its height, one way or the other.
    /// A straight line is up to 0.05 of the pitch beside it, so less than half of that is allowed.
    fn is_half_a_turn(&self, pitch: f64) -> bool {
        let [low, high] = self.across();
        let start = self.along(low);
        let goes = self.along(high) - start;
        let is = |share: f64| {
            let helix = (1.0 - 2.0 * share).acos() / PI;
            near(
                self.along(low + (high - low) * share),
                start + goes * helix,
                0.02 * pitch + 0.01,
            )
        };
        near(goes.abs(), pitch / 2.0, 0.1 * pitch)
            && [0.1, 0.25, 0.5, 0.75, 0.9].into_iter().all(is)
    }

    /// Whether the other one is the same curve further along the axis.
    fn same(&self, other: &Run) -> bool {
        let (a, b) = (self.across(), other.across());
        let far = |y: f64| other.along(y) - self.along(y);
        self.axis == other.axis
            && (0..2).all(|k| near(a[k], b[k], OFF))
            && [0.25, 0.5, 0.75, 1.0]
                .into_iter()
                .all(|s| near(far(a[0]), far(a[0] + (a[1] - a[0]) * s), OFF))
    }

    /// Whether it is a piece of one of these turns, as at the end of a thread, where a step cuts it off.
    fn is_piece_of(&self, turn: &Run, [first, last]: [f64; 2], pitch: f64) -> bool {
        let [low, high] = turn.across();
        let first_far = self.at[0][0] - turn.along(self.at[0][1]);
        let on = |p: &P| {
            low - OFF < p[1] && p[1] < high + OFF && near(p[0] - turn.along(p[1]), first_far, OFF)
        };
        let far = turn.along(low) + first_far;
        self.axis == turn.axis
            && first - 1.5 * pitch < far
            && far < last + 1.5 * pitch
            && self.at.iter().all(on)
    }
}

struct Runs {
    all: Vec<Run>,
    /// The numbers of the ends of each piece, first the lines, then the arcs.
    nodes: Vec<[usize; 2]>,
    /// Where these ends are.
    places: Vec<P>,
}

/// The curves of short pieces and arcs that go on from end to end and run across an axis, never back.
fn runs(group: &Group) -> Runs {
    let mut numbers = Nodes::default();
    let lines = &group.lines;
    let straight = lines.iter().map(|l| ([l.0, l.1], dist(l.0, l.1) <= LONG));
    // The reader makes arcs of the stretches of a turn that look like one.
    let round = group.arcs.iter().map(|c| (c.ends(), !c.whole()));
    let mut at: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let mut nodes: Vec<[usize; 2]> = Vec::new();
    // Where a long line touches, nothing ends: a turn runs from wall to wall.
    for (i, (ends, is_piece)) in straight.chain(round).enumerate() {
        let its = ends.map(|p| numbers.number(p));
        // A step that is too short to have two ends goes on nowhere.
        if is_piece && its[0] != its[1] {
            its.iter().for_each(|n| at.entry(*n).or_default().push(i));
        }
        nodes.push(if is_piece { its } else { NO_PIECE });
    }
    let mut used = vec![false; nodes.len()];
    let mut out = Vec::new();
    // A turn begins where nothing goes on, or at a wall that is drawn in pieces too.
    let starts = at.iter().filter(|(_, here)| here.len() != 2);
    for (start, first) in starts.flat_map(|(n, here)| here.iter().map(|i| (*n, *i))) {
        if used[first] {
            continue;
        }
        let (mut piece, mut node) = (first, start);
        let mut places = vec![(numbers.at[node], Some(node))];
        loop {
            used[piece] = true;
            let back = nodes[piece][1] == node;
            node = nodes[piece][usize::from(!back)];
            if let Some(arc) = piece.checked_sub(lines.len()).map(|i| group.arcs[i]) {
                let mut way: Vec<Place> =
                    arc.pieces().iter().skip(1).map(|l| (l.0, None)).collect();
                if back {
                    way.reverse();
                }
                places.extend(way);
            }
            places.push((numbers.at[node], Some(node)));
            match at[&node].as_slice() {
                &[a, b] if !used[a] || !used[b] => piece = if used[a] { b } else { a },
                _ => break,
            }
        }
        out.extend(run(&places));
    }
    Runs {
        all: out,
        nodes,
        places: numbers.at,
    }
}

/// A place of a curve, and its number when a piece ends there.
type Place = (P, Option<usize>);

/// The curve without the wall that it can run into: a flat stretch at its end is no piece of a turn.
fn without_walls(at: &mut Vec<Place>) {
    for _ in 0..2 {
        at.reverse();
        let Some(&(end, _)) = at.last() else { return };
        let level = |p: &&Place| near(p.0[1], end[1], LEVEL);
        let flat = at.iter().rev().take_while(level).count();
        let first = at[at.len() - flat].0;
        if (first[0] - end[0]).abs() > CLOSE {
            at.truncate(at.len() - flat + 1);
        }
    }
}

fn run(places: &[Place]) -> Option<Run> {
    let (a, b) = (places.first()?.0, places.last()?.0);
    let axis = usize::from((a[0] - b[0]).abs() > (a[1] - b[1]).abs());
    let turned = places.iter().map(|(p, n)| ([p[axis], p[1 - axis]], *n));
    let mut at: Vec<Place> = turned.collect();
    if a[1 - axis] > b[1 - axis] {
        at.reverse();
    }
    without_walls(&mut at);
    let by = at.iter().filter_map(|p| p.1).collect();
    // An arc that the reader made of a few steps can run back by a hair where the turn begins.
    let mut top = f64::NEG_INFINITY;
    let mut goes_on = true;
    let mut at: Vec<P> = at.into_iter().map(|p| p.0).collect();
    at.retain(|p| {
        goes_on &= p[1] > top - BACK;
        let is_new = p[1] > top;
        top = top.max(p[1]);
        is_new
    });
    (at.len() > PIECES && goes_on).then_some(Run { at, by, axis })
}

/// Of these curves, all equal, those that follow each other at one distance, by their places in `all`; and that distance.
fn follow(all: &[Run], mut same: Vec<usize>) -> Option<(Vec<usize>, f64)> {
    let place = |i: usize| all[i].at[0][0];
    same.sort_by(|a, b| place(*a).total_cmp(&place(*b)));
    let steps: Vec<f64> = same.windows(2).map(|w| place(w[1]) - place(w[0])).collect();
    let mut sorted = steps.clone();
    sorted.sort_by(f64::total_cmp);
    let pitch = *sorted.get(sorted.len() / 2)?;
    let even = steps.iter().all(|s| near(*s, pitch, OFF));
    (same.len() >= TURNS && pitch > CLOSE && even).then_some((same, pitch))
}

/// Takes the turns of threads out of the group, counts their lines, and keeps how wide each thread is.
pub fn without_turns(group: &mut Group) {
    let Runs { all, nodes, places } = runs(group);
    if all.len() < TURNS {
        return;
    }
    let mut looked = vec![false; all.len()];
    let mut turns_gone: Vec<usize> = Vec::new();
    let mut found: Vec<(usize, [f64; 2], f64)> = Vec::new();
    let mut others = Vec::new();
    for i in 0..all.len() {
        if looked[i] {
            continue;
        }
        let same: Vec<usize> = (i..all.len())
            .filter(|k| !looked[*k] && all[i].same(&all[*k]))
            .collect();
        same.iter().for_each(|k| looked[*k] = true);
        match follow(&all, same.clone()) {
            Some((turns, pitch)) if all[i].is_half_a_turn(pitch) => {
                let ends = [turns[0], turns[turns.len() - 1]].map(|k| all[k].at[0][0]);
                turns_gone.extend(turns);
                let [low, high] = all[i].across();
                group.threads.push(high - low);
                found.push((i, ends, pitch));
            }
            _ => others.extend(same),
        }
    }
    let is_cut_off = |i: &usize| {
        let mut turns = found.iter();
        turns.any(|(turn, ends, pitch)| all[*i].is_piece_of(&all[*turn], *ends, *pitch))
    };
    turns_gone.extend(others.into_iter().filter(is_cut_off));
    // What has both ends on one turn goes with it, and so does a step beside it that is too short to have two ends.
    let mut on: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for i in turns_gone {
        let its = all[i].by.iter();
        its.for_each(|n| on.entry(*n).or_default().push(i));
    }
    let its = |n: usize| on.get(&n).map_or(&[][..], Vec::as_slice);
    let goes = |(i, [a, b]): (usize, &[usize; 2])| {
        let beside = |p: P| on.keys().any(|n| dist(places[*n], p) < 2.0 * MEET);
        let is_step =
            a == b && *a != NO_PIECE[0] && group.lines.get(i).is_some_and(|l| beside(l.0));
        is_step || its(*a).iter().any(|i| its(*b).contains(i))
    };
    let gone: Vec<bool> = nodes.iter().enumerate().map(goes).collect();
    group.turns += gone.iter().filter(|g| **g).count();
    let mut left = gone.iter();
    group.lines.retain(|_| left.next().is_none_or(|g| !g));
    group.arcs.retain(|_| left.next().is_none_or(|g| !g));
}

#[cfg(test)]
mod tests {
    use super::super::page::{Arc, Line, circle};
    use super::*;

    /// Half turns of a thread around a level axis: from the left end on, each in so many pieces.
    fn thread(turns: usize, pitch: f64, r: f64, n: usize) -> Vec<Line> {
        let at = |i: usize, k: usize| {
            let turn = PI * k as f64 / n as f64;
            [
                100.0 + pitch * (i as f64 + turn / (2.0 * PI)),
                300.0 - r * turn.cos(),
            ]
        };
        (0..turns)
            .flat_map(|i| (0..n).map(move |k| (at(i, k), at(i, k + 1))))
            .collect()
    }

    fn left(lines: Vec<Line>) -> (usize, usize) {
        let mut group = Group {
            lines,
            ..Group::default()
        };
        without_turns(&mut group);
        (group.lines.len(), group.turns)
    }

    #[test]
    fn the_turns_of_a_thread_are_no_edges() {
        for (pitch, r, n) in [(3.0, 20.0, 12), (5.7, 34.0, 60), (1.2, 8.0, 24)] {
            assert_eq!(left(thread(8, pitch, r, n)), (0, 8 * n), "{pitch}");
            let upright = thread(8, pitch, r, n).into_iter();
            let upright = upright.map(|(a, b)| ([a[1], a[0]], [b[1], b[0]]));
            assert_eq!(left(upright.collect()), (0, 8 * n), "{pitch}");
        }
    }

    /// The reader has made arcs of some stretches already.
    #[test]
    fn a_turn_with_an_arc_in_it_goes_too() {
        let mut group = Group {
            lines: thread(8, 5.7, 34.0, 60),
            ..Group::default()
        };
        for i in (0..8).rev() {
            let cut: Vec<Line> = group.lines.drain(60 * i + 20..60 * i + 30).collect();
            let points: Vec<P> = [cut[0].0, cut[4].1, cut[9].1].to_vec();
            let Some((centre, radius)) = circle(&points) else {
                panic!("a bow");
            };
            let angle = |p: &P| (p[1] - centre[1]).atan2(p[0] - centre[0]);
            let turn = (angle(&points[2]) - angle(&points[0]) + PI).rem_euclid(2.0 * PI) - PI;
            let from = angle(&points[if turn < 0.0 { 2 } else { 0 }]);
            group.arcs.push(Arc {
                centre,
                radius,
                from,
                sweep: turn.abs(),
                id: 0,
                other: None,
            });
        }
        without_turns(&mut group);
        assert_eq!(
            (group.lines.len(), group.arcs.len(), group.turns),
            (0, 0, 408)
        );
    }

    #[test]
    fn the_edges_beside_them_stay_and_a_turn_that_is_cut_off_goes() {
        let mut lines = thread(6, 4.0, 20.0, 20);
        lines.extend(thread(7, 4.0, 20.0, 20).split_off(120).into_iter().take(9));
        let edges = [
            ([90.0, 280.0], [140.0, 280.0]),
            ([90.0, 320.0], [140.0, 320.0]),
            ([140.0, 280.0], [140.0, 320.0]),
        ];
        lines.extend(edges);
        assert_eq!(left(lines), (3, 129));
    }

    /// The walls are in pieces that end where the turns end, one step of a turn is hardly there, and an edge goes from end to end of a turn.
    #[test]
    fn walls_in_pieces_stay() {
        let turns = thread(8, 4.0, 20.0, 40);
        let mut lines = turns.clone();
        lines.push((turns[0].0, turns[39].1));
        let at = |x: f64, y: f64| [100.0 + x, y];
        for i in 0..18 {
            let x = 2.0 * f64::from(i);
            lines.extend([280.0, 320.0].map(|y| (at(x, y), at(x + 2.0, y))));
        }
        lines.push((turns[60].0, [turns[60].0[0] + 0.02, turns[60].0[1]]));
        assert_eq!(left(lines), (37, 321));
    }

    /// Hatching in pieces, grooves, equal round ends side by side, and a few turns: nobody may lose them.
    #[test]
    fn what_goes_on_in_another_way_stays() {
        let straight = |i: usize, k: usize| {
            [
                100.0 + 4.0 * i as f64 + 0.2 * k as f64,
                280.0 + 4.0 * k as f64,
            ]
        };
        let hatch = |i: usize| (0..10).map(move |k| (straight(i, k), straight(i, k + 1)));
        assert_eq!(left((0..9).flat_map(hatch).collect()), (90, 0));
        let groove = |i: usize| {
            let at = move |k: usize| [100.0 + 4.0 * i as f64, 280.0 + 4.0 * k as f64];
            (0..10).map(move |k| (at(k), at(k + 1)))
        };
        assert_eq!(left((0..9).flat_map(groove).collect()), (90, 0));
        let bow = |i: usize| {
            let at = move |k: usize| {
                let turn = PI * k as f64 / 12.0;
                [
                    100.0 + 9.0 * i as f64 + 4.0 * turn.sin(),
                    300.0 - 4.0 * turn.cos(),
                ]
            };
            (0..12).map(move |k| (at(k), at(k + 1)))
        };
        assert_eq!(left((0..9).flat_map(bow).collect()), (108, 0));
        assert_eq!(left(thread(TURNS - 1, 3.0, 20.0, 12)), (36, 0));
    }
}
