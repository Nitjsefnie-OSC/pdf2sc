//! How thick the ink is across a line, step by step along it, and how evenly that grows.
//! Provenance: port of `profile` in `web/page/scan-arrows.js`, of this repository. The straight line through values is common practice.

use super::fit::minus;
use super::grey::Ink;
use crate::shapes::{Point, distance};

pub struct Profile {
    /// The thickness of the ink across the line at each step; below zero when it reaches to one side only.
    pub out: Vec<f64>,
    /// From the outermost ink on one side to that on the other, when both are as far.
    pub wide: Vec<f64>,
    pub a: Point,
    pub way: Point,
    pub over: f64,
}

/// From `over` before its start to `over` behind its end.
pub fn profile(ink: &Ink, [a, b]: [Point; 2], over: f64, most: f64) -> Profile {
    let long = distance(a, b);
    let way = minus(b, a).map(|v| v / long);
    let n = (long + 2.0 * over).round() as usize;
    let (mut out, mut wide) = (vec![0.0; n + 1], vec![0.0; n + 1]);
    for i in 0..=n {
        let on = i as f64 - over;
        let [x, y] = [a[0] + way[0] * on, a[1] + way[1] * on];
        let at = |s: f64| ink.is(x - way[1] * s, y + way[0] * s);
        // The middle can lie beside the ink by a pixel.
        let Some(from) = [0.0, 0.7, -0.7].into_iter().find(|s| at(*s)) else {
            continue;
        };
        let (mut up, mut down) = (from, from);
        while up < most && at(up + 0.5) {
            up += 0.5;
        }
        while down > -most && at(down - 0.5) {
            down -= 0.5;
        }
        out[i] = up - down + 1.0;
        // One side alone is a line that starts here, not an arrow.
        if up.min(-down) < 0.18 * (up - down) {
            out[i] = -out[i];
        }
        let (mut left, mut right) = (0.0_f64, 0.0_f64);
        let mut s = 0.0;
        while s <= 0.4 * most {
            if at(s) {
                left = s;
            }
            if at(-s) {
                right = s;
            }
            s += 0.5;
        }
        if (left - right).abs() <= 1.6 + 0.12 * (left + right) {
            wide[i] = left + right + 1.0;
        }
    }
    Profile {
        out,
        wide,
        a,
        way,
        over,
    }
}

pub struct Ramp {
    pub slope: f64,
    pub fit: f64,
    /// Where it is nothing.
    pub zero: f64,
}

/// A straight line through the values from i to j.
pub fn ramp(list: &[f64], i: usize, j: usize) -> Option<Ramp> {
    let n = (j - i + 1) as f64;
    let (mut sx, mut sy, mut sxx, mut sxy, mut syy) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for (k, v) in list.iter().enumerate().take(j + 1).skip(i) {
        let (k, v) = (k as f64, v.abs());
        (sx, sy) = (sx + k, sy + v);
        (sxx, sxy, syy) = (sxx + k * k, sxy + k * v, syy + v * v);
    }
    let (xx, xy, yy) = (sxx - sx * sx / n, sxy - sx * sy / n, syy - sy * sy / n);
    (xx != 0.0 && yy != 0.0 && xy != 0.0).then(|| Ramp {
        slope: xy / xx,
        fit: xy * xy / (xx * yy),
        zero: sx / n - sy / n / xy * xx,
    })
}
