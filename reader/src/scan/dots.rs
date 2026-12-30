//! Small filled rounds on the lines of a picture: a dimension line can end in a dot in place of an arrow head. The rules for the
//! sizes know such a dot from a PDF (sizes/ends.rs) and ask there for the line that ends in it and the one that crosses it; here it
//! is only found. How far each pixel of ink is from the paper is a chamfer distance, a textbook method.
//! Provenance: original code.

use super::grey::Ink;
use crate::shapes::Point;

/// A dot: its middle, and how wide it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dot {
    pub centre: Point,
    pub wide: f64,
}

/// Heights of a capital: the smallest and the largest dot. The point of a number is smaller and stands alone.
const WIDE: [f64; 2] = [0.24, 1.0];
/// Pixels: a smaller one is the knot where two lines cross.
const LEAST: f64 = 4.5;
/// Of its radius: so deep in the ink lies the heart of a dot. A line that is so wide is as wide as the dot, and then it is none.
const HEART: f64 = 0.6;
/// The steps of the distance: 3 to the side, 4 over a corner.
const STEP: [u16; 2] = [3, 4];

/// How far each pixel of ink is from the paper, in thirds of a pixel. 0 on the paper, and where `on` says that it is no line.
fn depth(ink: &Ink, on: impl Fn(usize) -> bool) -> Vec<u16> {
    let (w, h) = (ink.w, ink.h);
    let mut d: Vec<u16> = (0..ink.b.len())
        .map(|i| if ink.b[i] == 1 && on(i) { u16::MAX } else { 0 })
        .collect();
    let [side, corner] = STEP;
    // The outermost pixels are never ink.
    for y in 1..h.saturating_sub(1) {
        for x in 1..w - 1 {
            let i = y * w + x;
            if d[i] > 0 {
                let above = (d[i - w - 1].min(d[i - w + 1]) + corner).min(d[i - w] + side);
                d[i] = d[i].min(above).min(d[i - 1] + side);
            }
        }
    }
    for y in (1..h.saturating_sub(1)).rev() {
        for x in (1..w - 1).rev() {
            let i = y * w + x;
            if d[i] > 0 {
                let below = (d[i + w - 1].min(d[i + w + 1]) + corner).min(d[i + w] + side);
                d[i] = d[i].min(below).min(d[i + 1] + side);
            }
        }
    }
    d
}

/// The heart of the blob around this deepest place: the middle of all that lies nearly as deep and hangs together. None: it is
/// longer than a round one is, as that of a thick line, of an arrow head or of a filled face.
fn heart(d: &[u16], w: usize, start: usize, seen: &mut [bool]) -> Option<Point> {
    let radius = f64::from(d[start]) / f64::from(STEP[0]);
    let least = (HEART * f64::from(d[start])).ceil() as u16;
    // The heart of a round is 0.4 of its radius around the middle.
    let most = (2.0 * (1.0 - HEART) * radius + 2.5).ceil() as usize;
    let (x0, y0) = (start % w, start / w);
    let (mut lo, mut hi) = ([x0, y0], [x0, y0]);
    let (mut sum, mut n) = ([0.0, 0.0], 0.0);
    let mut todo = vec![start];
    let mut own = vec![start];
    seen[start] = true;
    let mut round = true;
    while let Some(i) = todo.pop() {
        let (x, y) = (i % w, i / w);
        (lo, hi) = ([lo[0].min(x), lo[1].min(y)], [hi[0].max(x), hi[1].max(y)]);
        if hi[0] - lo[0] > most || hi[1] - lo[1] > most || d[i] > d[start] {
            round = false;
            break;
        }
        sum = [sum[0] + x as f64, sum[1] + y as f64];
        n += 1.0;
        for k in [i - w, i - 1, i + 1, i + w] {
            if d[k] >= least && !seen[k] {
                seen[k] = true;
                own.push(k);
                todo.push(k);
            }
        }
    }
    if !round {
        // Another start may find the same blob round: only what was looked at for this one is given back.
        own.into_iter().for_each(|k| seen[k] = false);
        seen[start] = true;
        return None;
    }
    Some([sum[0] / n, sum[1] / n])
}

/// In how many separate pieces ink lies on the circle of this radius, and how much of the circle they take.
fn spokes(ink: &Ink, centre: Point, radius: f64) -> (usize, f64) {
    let n = (std::f64::consts::TAU * radius).ceil().max(16.0) as usize;
    let at = |k: usize| {
        let a = std::f64::consts::TAU * (k % n) as f64 / n as f64;
        ink.is(centre[0] + radius * a.cos(), centre[1] + radius * a.sin())
    };
    let pieces = (0..n).filter(|k| at(*k) && !at(k + 1)).count();
    let share = (0..n).filter(|k| at(*k)).count() as f64 / n as f64;
    (pieces, share)
}

/// The dots on the lines. `on`: is this pixel ink of a line, and of no letter?
pub fn dots(ink: &Ink, cap: f64, on: impl Fn(usize) -> bool) -> Vec<Dot> {
    let d = depth(ink, on);
    let unit = f64::from(STEP[0]);
    let least = (0.5 * WIDE[0] * cap).max(0.5 * LEAST) * unit;
    let most = 0.5 * WIDE[1] * cap * unit;
    let w = ink.w;
    let mut seen = vec![false; d.len()];
    let mut out: Vec<Dot> = Vec::new();
    for i in 0..d.len() {
        let deep = f64::from(d[i]);
        if deep < least || deep > most || seen[i] {
            continue;
        }
        // Only from a deepest place: no pixel beside it lies deeper.
        let around = [
            i - w - 1,
            i - w,
            i - w + 1,
            i - 1,
            i + 1,
            i + w - 1,
            i + w,
            i + w + 1,
        ];
        if around.iter().any(|k| d[*k] > d[i]) {
            continue;
        }
        let Some(centre) = heart(&d, w, i, &mut seen) else {
            continue;
        };
        let radius = deep / unit;
        // Lines leave a dot, at least two, and between them there is paper around it.
        let (lines, share) = spokes(ink, centre, 1.5 * radius + 1.5);
        if lines < 2 || share > 0.5 {
            continue;
        }
        if out
            .iter()
            .all(|o| (o.centre[0] - centre[0]).hypot(o.centre[1] - centre[1]) > radius)
        {
            out.push(Dot {
                centre,
                wide: 2.0 * radius,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ink of 200 by 120 pixels, painted by `is`.
    fn ink(is: impl Fn(f64, f64) -> bool) -> Ink {
        let (w, h) = (200, 120);
        let b = (0..w * h).map(|i| {
            let (x, y) = (i % w, i / w);
            let inside = x > 0 && y > 0 && x < w - 1 && y < h - 1;
            u8::from(inside && is(x as f64, y as f64))
        });
        Ink {
            w,
            h,
            b: b.collect(),
        }
    }

    fn line(x: f64, y: f64, a: [f64; 2], b: [f64; 2], wide: f64) -> bool {
        let (way, to) = ([b[0] - a[0], b[1] - a[1]], [x - a[0], y - a[1]]);
        let long = way[0].hypot(way[1]);
        let along = (to[0] * way[0] + to[1] * way[1]) / long;
        let off = (to[0] * way[1] - to[1] * way[0]).abs() / long;
        along >= 0.0 && along <= long && off <= wide / 2.0
    }

    /// A dimension line that ends in a dot on its extension line; beside it the same without a dot, a thick line, an arrow
    /// head on a line, and the point of a number, which stands alone.
    #[test]
    fn a_dot_is_a_round_blob_where_lines_meet() {
        let disc = |x: f64, y: f64, c: [f64; 2], r: f64| (x - c[0]).hypot(y - c[1]) <= r;
        let head = |x: f64, y: f64| {
            // Its tip at (150, 90), 24 long and 10 wide at its back.
            let along = 150.0 - x;
            (0.0..=24.0).contains(&along) && (y - 90.0).abs() <= along * 5.0 / 24.0
        };
        let picture = ink(|x, y| {
            line(x, y, [40.0, 10.0], [40.0, 70.0], 2.0)
                || line(x, y, [40.0, 40.0], [120.0, 40.0], 2.0)
                || disc(x, y, [40.0, 40.0], 5.0)
                || line(x, y, [120.0, 10.0], [120.0, 70.0], 2.0)
                || line(x, y, [10.0, 100.0], [100.0, 100.0], 9.0)
                || line(x, y, [110.0, 90.0], [190.0, 90.0], 2.0)
                || line(x, y, [150.0, 75.0], [150.0, 105.0], 2.0)
                || head(x, y)
                || disc(x, y, [170.0, 30.0], 5.0)
        });
        let found = dots(&picture, 24.0, |_| true);
        assert_eq!(found.len(), 1, "{found:?}");
        let dot = found[0];
        assert!((dot.centre[0] - 40.0).abs() < 1.0 && (dot.centre[1] - 40.0).abs() < 1.0);
        assert!((dot.wide - 10.0).abs() < 2.5, "{dot:?}");
        // What is a letter is no dot.
        assert!(dots(&picture, 24.0, |_| false).is_empty());
    }
}
