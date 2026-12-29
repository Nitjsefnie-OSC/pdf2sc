//! Circles of a part that is seen aslant (#201): each of them is an ellipse then, and all that lie in planes of one direction are
//! equally flat and lie the same way. Two such whole ones tell a picture of a round part from a view, which has circles there. One
//! alone can be an oval of the part.
//! Provenance: original code; plane geometry, the middle form of an ellipse by least squares.

use super::heaps::Heap;
use super::page::{Arc, Line, P, bounds, dist};
use std::f64::consts::PI;

/// Points: two ends of a curve's steps are one place.
const JOINT: f64 = 0.1;
/// Points: so far a step may end beside the ellipse, and this share of its length more.
const BESIDE: (f64, f64) = (0.15, 0.005);
/// A whole curve has at least so many steps: the reader makes eight of each piece.
const STEPS: usize = 12;

/// How flat it is, 1 for a circle, and the angle of its long way.
type Oval = (f64, f64);

pub fn seen_aslant(shape: &Heap) -> bool {
    let all = ovals(shape);
    let alike = |a: &Oval, b: &Oval| {
        let turn = (a.1 - b.1).rem_euclid(PI);
        (a.0 - b.0).abs() < 0.08 && turn.min(PI - turn) < 0.1
    };
    (0..all.len()).any(|i| all[..i].iter().any(|b| alike(&all[i], b)))
}

/// The whole ellipses of a shape. Those with one middle count once: they can be the two edges of one oval ring.
fn ovals(shape: &Heap) -> Vec<Oval> {
    let mut steps: Vec<Line> = Vec::new();
    let arcs = shape.arcs.iter().filter(|c| !c.whole());
    for l in shape
        .lines
        .iter()
        .copied()
        .chain(arcs.flat_map(Arc::pieces))
    {
        let same = |k: &Line| {
            dist(k.0, l.0) < JOINT && dist(k.1, l.1) < JOINT
                || dist(k.0, l.1) < JOINT && dist(k.1, l.0) < JOINT
        };
        if dist(l.0, l.1) > 1e-6 && !steps.iter().any(same) {
            steps.push(l);
        }
    }
    let mut used = vec![false; steps.len()];
    let mut found: Vec<(P, Oval)> = Vec::new();
    for i in 0..steps.len() {
        let Some(way) = around(&steps, &used, i) else {
            continue;
        };
        way.iter().for_each(|(k, _)| used[*k] = true);
        let points: Vec<P> = way.iter().map(|(_, p)| *p).collect();
        if let Some((middle, oval)) = ellipse(&points)
            && !found.iter().any(|(m, _)| dist(*m, middle) < 1.0)
        {
            found.push((middle, oval));
        }
    }
    found.into_iter().map(|(_, oval)| oval).collect()
}

/// From this step on, each time to the one that turns least and to the same side, until it is back: the steps, and where each begins.
fn around(steps: &[Line], used: &[bool], first: usize) -> Option<Vec<(usize, P)>> {
    if used[first] {
        return None;
    }
    let (start, mut at) = steps[first];
    let mut way = [at[0] - start[0], at[1] - start[1]];
    let (mut out, mut side) = (vec![(first, start)], 0.0);
    while dist(at, start) > JOINT {
        let on = |k: usize| {
            let (a, b) = steps[k];
            let far = match (dist(a, at) < JOINT, dist(b, at) < JOINT) {
                (true, false) => b,
                (false, true) => a,
                _ => return None,
            };
            let next = [far[0] - at[0], far[1] - at[1]];
            let cross = way[0] * next[1] - way[1] * next[0];
            let turn = cross.atan2(way[0] * next[0] + way[1] * next[1]);
            (turn.abs() < 1.2 && turn * side >= 0.0).then_some((k, far, next, turn))
        };
        let free = (0..steps.len()).filter(|k| !used[*k] && !out.iter().any(|o| o.0 == *k));
        let next = free
            .filter_map(on)
            .min_by(|a, b| a.3.abs().total_cmp(&b.3.abs()))?;
        out.push((next.0, at));
        (at, way) = (next.1, next.2);
        if next.3.abs() > 0.01 {
            side = next.3;
        }
    }
    (out.len() >= STEPS).then_some(out)
}

/// The middle of the ellipse on which all these points lie, and its form. None for a circle, and for what is no ellipse.
fn ellipse(points: &[P]) -> Option<(P, Oval)> {
    let [x0, y0, x1, y1] = bounds(points);
    let middle = [(x0 + x1) / 2.0, (y0 + y1) / 2.0];
    let size = (x1 - x0).max(y1 - y0) / 2.0;
    // a x² + b x y + c y² = 1 about the middle.
    let row = |p: &P| {
        let (x, y) = ((p[0] - middle[0]) / size, (p[1] - middle[1]) / size);
        [x * x, x * y, y * y]
    };
    let rows: Vec<[f64; 3]> = points.iter().map(row).collect();
    let mut m = [[0.0; 4]; 3];
    for r in &rows {
        for i in 0..3 {
            (0..3).for_each(|k| m[i][k] += r[i] * r[k]);
            m[i][3] += r[i];
        }
    }
    let [a, b, c] = solved(m)?;
    // The two ways square to each other in which the form has no mixed part.
    let (half, by) = ((a + c) / 2.0, ((a - c) / 2.0).hypot(b / 2.0));
    let (long, short) = (size / (half - by).sqrt(), size / (half + by).sqrt());
    if !long.is_finite() || !short.is_finite() {
        return None;
    }
    let slack = BESIDE.0 + BESIDE.1 * long;
    let on = |r: &[f64; 3]| {
        let far = (a * r[0] + b * r[1] + c * r[2]).max(0.0).sqrt() - 1.0;
        far.abs() * short < slack
    };
    let flat = short / long;
    let turn = 0.5 * b.atan2(a - c) + PI / 2.0;
    // A circle on paper, or nearly one, or no more than a slit: nothing to tell.
    ((0.1..0.95).contains(&flat) && rows.iter().all(on)).then_some((middle, (flat, turn)))
}

/// Three equations with three unknowns.
fn solved(mut m: [[f64; 4]; 3]) -> Option<[f64; 3]> {
    for i in 0..3 {
        let best = (i..3).max_by(|a, b| m[*a][i].abs().total_cmp(&m[*b][i].abs()))?;
        m.swap(i, best);
        if m[i][i].abs() < 1e-9 {
            return None;
        }
        let from = m[i];
        for (_, row) in m.iter_mut().enumerate().filter(|(k, _)| *k != i) {
            let by = row[i] / from[i];
            (0..4).for_each(|k| row[k] -= by * from[k]);
        }
    }
    Some([m[0][3] / m[0][0], m[1][3] / m[1][1], m[2][3] / m[2][2]])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn steps(c: P, long: f64, short: f64, turn: f64) -> Vec<P> {
        let at = |i: i32| {
            let t = f64::from(i) * PI / 16.0;
            let (x, y) = (long * t.cos(), short * t.sin());
            [
                c[0] + x * turn.cos() - y * turn.sin(),
                c[1] + x * turn.sin() + y * turn.cos(),
            ]
        };
        (0..32).map(at).collect()
    }

    #[test]
    fn an_ellipse_is_known_by_its_form_and_its_way() {
        for turn in [0.0, 0.4, 1.5, 2.6] {
            let (middle, (flat, way)) = ellipse(&steps([50.0, 60.0], 20.0, 12.0, turn)).unwrap();
            assert!(dist(middle, [50.0, 60.0]) < 0.5);
            assert!((flat - 0.6).abs() < 0.02, "{flat}");
            let off = (way - turn).rem_euclid(PI);
            assert!(off.min(PI - off) < 0.03, "{turn}: {way}");
        }
    }

    #[test]
    fn a_circle_and_a_slot_are_none() {
        assert!(ellipse(&steps([50.0, 60.0], 20.0, 20.0, 0.0)).is_none());
        // Two half circles of 8 with 24 between their middles.
        let slot = steps([0.0, 0.0], 8.0, 8.0, 0.0);
        let slot: Vec<P> = slot
            .iter()
            .map(|p| [p[0] + 12.0 * p[0].signum(), p[1]])
            .collect();
        assert!(ellipse(&slot).is_none());
    }
}
