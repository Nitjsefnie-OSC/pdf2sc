//! Circles that fell into pieces where other lines cross them, such as the center lines of a hole, become whole again.
//! Provenance: original code.

use super::grey::Ink;
use super::lines::{Bow, Stroke};
use std::f64::consts::TAU;

/// So much of a circle is there already before the ink is asked for the rest.
const MOST: f64 = 0.6;
/// So much of it has to be ink.
const INK: f64 = 0.93;

/// How much of the circle of this arc is ink.
fn share(ink: &Ink, b: &Bow) -> f64 {
    let n = (TAU * b.circle.radius).round().max(24.0) as usize;
    let on = |i: &usize| {
        let p = b.circle.at(TAU * *i as f64 / n as f64);
        ink.near(p[0], p[1])
    };
    (0..n).filter(on).count() as f64 / n as f64
}

/// `slip`: so far a piece can lie beside its circle.
pub fn closed(strokes: &mut Vec<Stroke>, bows: &mut Vec<Bow>, ink: &Ink, slip: f64) {
    for b in bows.iter_mut().filter(|b| !b.is_whole()) {
        if b.sweep > MOST * TAU && share(ink, b) > INK {
            (b.from, b.sweep) = (0.0, TAU);
        }
    }
    let whole: Vec<Bow> = bows.iter().filter(|b| b.is_whole()).cloned().collect();
    // What is left of its pieces lies on it.
    let is_piece = |points: &[[f64; 2]], long: f64| {
        let mut all = whole.iter();
        all.any(|w| long < 2.0 * w.circle.radius && w.circle.worst(points) < slip)
    };
    bows.retain(|b| {
        let some = [0.0, 0.25, 0.5, 0.75, 1.0].map(|k| b.at(k));
        b.is_whole() || !is_piece(&some, b.sweep * b.circle.radius)
    });
    strokes.retain(|s| {
        let middle = [0, 1].map(|k| (s.a[k] + s.b[k]) / 2.0);
        let long = s.long();
        // A dash of a center line crosses the circle, and does not lie on it.
        long < 2.0 * slip || !is_piece(&[s.a, middle, s.b], long)
    });
}
