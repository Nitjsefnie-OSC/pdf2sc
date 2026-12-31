//! The grey of a picture under the lines that were found on it, for who has to know whether a round line goes on or is in dashes:
//! pieces of a circle that are joined, or a few chords in its place, do not say it any more.
//! Provenance: original code; the darkness across a line, added up, is the same wherever the line lies between the pixels, and a
//! blur does not change it.

use super::grey::Grey;
use crate::shapes::Point;
use std::f64::consts::TAU;

/// A share of what the line has at its middle place: with less there is a gap.
const GAP: f64 = 0.55;

pub struct Light {
    pub(super) pic: Grey,
    pub(super) paper: u8,
    /// How many points a pixel is.
    pub(super) scale: f64,
}

impl Light {
    /// How many gaps this circle has, all in points. `slip`: so far the line may be from where the circle says.
    pub fn gaps(&self, centre: Point, radius: f64, slip: f64) -> usize {
        let [x, y] = centre.map(|v| v / self.scale - 0.5);
        let (r, slip) = (radius / self.scale, slip / self.scale);
        let across = (2.0 * slip).ceil().max(2.0) as usize;
        let n = (2.0 * TAU * r).ceil().clamp(24.0, 4000.0) as usize;
        let dark = |k: usize| -> f64 {
            let (sin, cos) = (TAU * k as f64 / n as f64).sin_cos();
            let at = |i: usize| r - slip + 2.0 * slip * i as f64 / across as f64;
            let light = |far: f64| self.pic.between(x + far * cos, y + far * sin);
            (0..=across)
                .map(|i| (f64::from(self.paper) - light(at(i))).max(0.0))
                .sum()
        };
        let all: Vec<f64> = (0..n).map(dark).collect();
        let mut sorted = all.clone();
        sorted.sort_by(f64::total_cmp);
        let least = GAP * sorted[n / 2];
        // A gap begins where paper follows ink, all the way round.
        (0..n)
            .filter(|k| all[*k] < least && all[(k + n - 1) % n] >= least)
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A circle with a radius of 12 pixels, two wide, whose line is there where `is` says so.
    fn drawn(is: impl Fn(f64) -> bool) -> Light {
        let (w, h) = (40, 40);
        let mut g = vec![255_u8; w * h];
        for (i, to) in g.iter_mut().enumerate() {
            let [x, y] = [i % w, i / w].map(|v| v as f64 - 19.3);
            let off = (x.hypot(y) - 12.0).abs();
            if is(y.atan2(x).rem_euclid(TAU)) {
                *to = (255.0 * (off - 0.5).clamp(0.0, 1.0)) as u8;
            }
        }
        Light {
            pic: Grey { w, h, g },
            paper: 255,
            scale: 0.5,
        }
    }

    #[test]
    fn a_line_that_goes_on_has_no_gap_and_dashes_have_theirs() {
        let gaps = |l: Light| l.gaps([9.9, 9.9], 6.0, 1.0);
        assert_eq!(gaps(drawn(|_| true)), 0);
        assert_eq!(gaps(drawn(|a| a > 0.4)), 1);
        assert_eq!(gaps(drawn(|a| (a * 8.0 / TAU).fract() < 0.7)), 8);
    }
}
