//! One arrow head of a picture: where it stands, and whether only its line is behind it.
//! Provenance: port of `web/page/scan-arrows.js`, of this repository. Original code.

use super::grey::Ink;
use crate::shapes::Point;

#[derive(Clone, Debug)]
pub struct Arrow {
    pub tip: Point,
    /// Out of the arrow over its tip.
    pub way: Point,
    pub long: f64,
    pub wide: f64,
    /// How thick its line is.
    pub(super) line: f64,
    /// It ends at a line that crosses there.
    pub(super) stop: bool,
    pub(super) fit: f64,
    /// Where it stands along its line.
    pub(super) s: f64,
    /// Only the grey of the picture shows it (slim.rs): the ink alone does not.
    pub weighed: bool,
}

impl Arrow {
    #[cfg(test)]
    pub fn at(tip: Point, way: Point, long: f64) -> Self {
        Self {
            tip,
            way,
            long,
            wide: long / 3.0,
            line: 2.0,
            stop: true,
            fit: 0.0,
            s: 0.0,
            weighed: false,
        }
    }

    /// Behind an arrow there is only its line. Where a line touches a circle the ink grows in the same way, but then both go on.
    pub(super) fn ends(&self, ink: &Ink, cap: f64) -> bool {
        let half = self.wide / 2.0;
        let (mut seen, mut full) = (0, 0);
        for k in 0..6 {
            let back = self.long + cap * (0.12 + 0.05 * f64::from(k));
            for side in [-1.0, 1.0] {
                for share in [0.7, 1.0, 1.3] {
                    let out = side * (half * share).max(self.line / 2.0 + 1.5);
                    let [x, y] = [0, 1].map(|i| self.tip[i] - self.way[i] * back);
                    seen += 1;
                    let is = ink.is(x - self.way[1] * out, y + self.way[0] * out);
                    full += usize::from(is);
                }
            }
        }
        4 * full < seen
    }

    /// Is this stroke only its own ink? It lies in the body, to a pixel, and aslant to the line of the head.
    pub(super) fn has_barb(&self, ends: [Point; 2]) -> bool {
        let [u, v] = self.way;
        let [p, q] = ends.map(|p| {
            let [x, y] = [0, 1].map(|k| self.tip[k] - p[k]);
            [x * u + y * v, x * v - y * u]
        });
        let is_in = |[back, out]: [f64; 2]| {
            back > -1.0 && back < self.long + 1.0 && out.abs() < self.wide / 2.0 + 1.0
        };
        let [along, across] = [0, 1].map(|k| (p[k] - q[k]).abs());
        is_in(p) && is_in(q) && across > 0.3 * along
    }

    /// It as a filled shape with three corners, as a CAD program would draw it.
    pub fn corners(&self) -> Vec<Point> {
        let half = self.wide.min(self.long / 1.6) / 2.0;
        let ([x, y], [u, v]) = (self.tip, self.way);
        let back = [x - u * self.long, y - v * self.long];
        vec![
            self.tip,
            [back[0] - v * half, back[1] + u * half],
            [back[0] + v * half, back[1] - u * half],
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_slanted_stroke_in_the_body_is_a_barb() {
        let head = Arrow {
            wide: 20.0,
            ..Arrow::at([100.0, 50.0], [1.0, 0.0], 10.0)
        };
        for (ends, is) in [
            ([[94.0, 50.0], [90.0, 58.0]], true),
            // Its own line, also a short one; the line that crosses at the tip; one that goes on.
            ([[100.0, 50.0], [90.0, 50.0]], false),
            ([[100.0, 20.0], [100.0, 80.0]], false),
            ([[94.0, 50.0], [80.0, 64.0]], false),
        ] {
            assert_eq!(head.has_barb(ends), is, "{ends:?}");
        }
    }
}
