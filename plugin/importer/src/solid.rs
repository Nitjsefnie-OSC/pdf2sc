//! The part as its features say it, without SolidCraft: which places are inside, and where a straight line along an axis runs
//! through it.
//! Provenance: original code; plane geometry, and sets of places that are joined, kept and cut (constructive solid geometry).

use crate::model::{Curve, Extent, Feature, How, Spot};
use std::f64::consts::TAU;

pub type P3 = [f64; 3];
/// From where to where, along a line.
pub type Span = [f64; 2];

/// Farther than any part is large, in mm.
const FAR: f64 = 1e9;

/// A side of a profile, in the two axes that its plane has, in the order x, y, z. An arc runs counter-clockwise.
#[derive(Clone, Copy, Debug)]
pub enum Side {
    Line([f64; 2], [f64; 2]),
    Arc {
        centre: [f64; 2],
        radius: f64,
        from: f64,
        sweep: f64,
    },
}

/// Where the line on which coordinate `1 - k` is `at` crosses these sides, by coordinate `k`, in order.
fn crossings(sides: &[Side], k: usize, at: f64) -> Vec<f64> {
    let mut out = Vec::new();
    for side in sides {
        match *side {
            Side::Line(p, q) => {
                let (a, b) = (p[1 - k], q[1 - k]);
                if (a > at) != (b > at) {
                    out.push(p[k] + (q[k] - p[k]) * (at - a) / (b - a));
                }
            }
            Side::Arc {
                centre,
                radius,
                from,
                sweep,
            } => {
                let off = at - centre[1 - k];
                if off.abs() >= radius {
                    continue;
                }
                let half = (radius * radius - off * off).sqrt();
                for along in [-half, half] {
                    let turn = if k == 0 {
                        off.atan2(along)
                    } else {
                        along.atan2(off)
                    };
                    if (turn - from).rem_euclid(TAU) < sweep {
                        out.push(centre[k] + along);
                    }
                }
            }
        }
    }
    out.sort_by(f64::total_cmp);
    out
}

/// One feature, or what is cut away for a section.
#[derive(Clone, Debug)]
pub enum Shape {
    /// Along `axis`, from where to where.
    Long {
        axis: usize,
        sides: Vec<Side>,
        reach: Span,
    },
    /// Around the axis X: the sides are given along it and away from it.
    Around(Vec<Side>),
    /// All beyond `at` on the side of `sign`.
    Half { axis: usize, sign: f64, at: f64 },
}

/// The two other axes, in order.
pub fn others(axis: usize) -> [usize; 2] {
    match axis {
        0 => [1, 2],
        1 => [0, 2],
        _ => [0, 1],
    }
}

fn pairs(all: &[f64]) -> Vec<Span> {
    all.as_chunks().0.to_vec()
}

impl Shape {
    fn has(&self, p: P3) -> bool {
        let beyond = |sides: &[Side], [u, v]: [f64; 2]| {
            let after = crossings(sides, 0, v).into_iter().filter(|x| *x > u);
            after.count() % 2 == 1
        };
        match self {
            Shape::Long { axis, sides, reach } => {
                let [a, b] = others(*axis);
                p[*axis] > reach[0] && p[*axis] < reach[1] && beyond(sides, [p[a], p[b]])
            }
            Shape::Around(sides) => beyond(sides, [p[0], p[1].hypot(p[2])]),
            Shape::Half { axis, sign, at } => (p[*axis] - at) * sign > 0.0,
        }
    }

    /// The parts of the line through `p` along `way` that are inside.
    fn along(&self, p: P3, way: usize) -> Vec<Span> {
        match self {
            Shape::Half { axis, .. } if *axis != way => {
                Vec::from_iter(self.has(p).then_some([-FAR, FAR]))
            }
            Shape::Half { sign, at, .. } if *sign > 0.0 => vec![[*at, FAR]],
            Shape::Half { at, .. } => vec![[-FAR, *at]],
            Shape::Long { axis, reach, .. } if *axis == way => {
                let mut inside = p;
                inside[way] = (reach[0] + reach[1]) / 2.0;
                Vec::from_iter(self.has(inside).then_some(*reach))
            }
            Shape::Long { axis, sides, reach } => {
                if p[*axis] <= reach[0] || p[*axis] >= reach[1] {
                    return Vec::new();
                }
                let two = others(*axis);
                let k = usize::from(two[1] == way);
                pairs(&crossings(sides, k, p[two[1 - k]]))
            }
            Shape::Around(sides) if way == 0 => pairs(&crossings(sides, 0, p[1].hypot(p[2]))),
            Shape::Around(sides) => {
                let off = p[3 - way];
                let mut out = Vec::new();
                for [from, to] in pairs(&crossings(sides, 1, p[0])) {
                    if to <= off.abs() {
                        continue;
                    }
                    let far = |r: f64| (r * r - off * off).max(0.0).sqrt();
                    if from <= off.abs() {
                        out.push([-far(to), far(to)]);
                    } else {
                        out.extend([[-far(to), -far(from)], [far(from), far(to)]]);
                    }
                }
                out.sort_by(|a: &Span, b| a[0].total_cmp(&b[0]));
                out
            }
        }
    }
}

/// What both lists have (`cut`: what only the first one has). Both are in order, and their parts do not touch.
fn both(a: &[Span], b: &[Span], cut: bool) -> Vec<Span> {
    let mut out = Vec::new();
    for &[from, to] in a {
        let mut at = from;
        for &[low, high] in b.iter().filter(|s| s[1] > from && s[0] < to) {
            if cut {
                out.push([at, low]);
                at = high;
            } else {
                out.push([low.max(from), high.min(to)]);
            }
        }
        if cut {
            out.push([at, to]);
        }
    }
    out.retain(|s| s[1] > s[0]);
    out
}

#[derive(Clone, Debug)]
pub struct Solid {
    pub shapes: Vec<(Shape, How)>,
    /// Its least and its greatest place.
    pub ends: [P3; 2],
}

fn sides(feature: &Feature) -> Option<Vec<Side>> {
    // On the plane XZ the second direction of a sketch is that of -z.
    let flip = if feature.axis == 1 { -1.0 } else { 1.0 };
    let at = |s: &Spot| [s[0].value, s[1].value * flip];
    let turn = |c: [f64; 2], p: [f64; 2]| (p[1] - c[1]).atan2(p[0] - c[0]);
    let side = |c: &Curve| {
        Some(match c {
            Curve::Line(p, q) => Side::Line(at(p), at(q)),
            Curve::Circle { centre, diameter } => Side::Arc {
                centre: at(centre),
                radius: Some(diameter.value / 2.0).filter(|r| *r > 0.0)?,
                from: 0.0,
                sweep: TAU,
            },
            Curve::Arc {
                centre,
                from,
                to,
                clockwise,
            } => {
                let (c, p, q) = (at(centre), at(from), at(to));
                let (p, q) = if *clockwise == (flip > 0.0) {
                    (q, p)
                } else {
                    (p, q)
                };
                let (from, radius) = (turn(c, p), (p[0] - c[0]).hypot(p[1] - c[1]));
                let even = (radius - (q[0] - c[0]).hypot(q[1] - c[1])).abs() < 1e-6;
                let sweep = (turn(c, q) - from).rem_euclid(TAU);
                (even && radius > 0.0).then_some(Side::Arc {
                    centre: c,
                    radius,
                    from,
                    sweep,
                })?
            }
        })
    };
    feature.curves.iter().map(side).collect()
}

fn shape(feature: &Feature) -> Option<Shape> {
    let sides = sides(feature)?;
    let at = feature.offset.as_ref().map_or(0.0, |o| o.value);
    let reach = match &feature.extent {
        Extent::Around => return (feature.axis != 0).then_some(Shape::Around(sides)),
        Extent::Through => [at, FAR],
        Extent::Far {
            distance,
            negative,
            back,
        } => {
            let back = back.as_ref().map_or(0.0, |b| b.value);
            if *negative {
                [at - distance.value, at + back]
            } else {
                [at - back, at + distance.value]
            }
        }
    };
    let axis = feature.axis;
    (reach[1] > reach[0]).then_some(Shape::Long { axis, sides, reach })
}

/// The least and the greatest place of some sides.
fn ends(sides: &[Side]) -> [[f64; 2]; 2] {
    let mut out = [[f64::INFINITY; 2], [f64::NEG_INFINITY; 2]];
    let mut add = |p: [f64; 2]| {
        for k in 0..2 {
            out[0][k] = out[0][k].min(p[k]);
            out[1][k] = out[1][k].max(p[k]);
        }
    };
    for side in sides {
        match *side {
            Side::Line(p, q) => [p, q].into_iter().for_each(&mut add),
            // A little more than an arc has is no harm: other shapes and `seen` say what is there.
            Side::Arc { centre, radius, .. } => {
                add(centre.map(|c| c - radius));
                add(centre.map(|c| c + radius));
            }
        }
    }
    out
}

impl Solid {
    /// None when a feature is not one that this module knows.
    pub fn new(features: &[Feature]) -> Option<Self> {
        let shapes: Option<Vec<(Shape, How)>> =
            features.iter().map(|f| Some((shape(f)?, f.how))).collect();
        let shapes = shapes?;
        let box_ = match &shapes.first()?.0 {
            Shape::Long { axis, sides, reach } => {
                let ([low, high], [a, b]) = (ends(sides), others(*axis));
                let mut out = [[0.0; 3]; 2];
                for (i, side) in [low, high].into_iter().enumerate() {
                    out[i][*axis] = reach[i];
                    (out[i][a], out[i][b]) = (side[0], side[1]);
                }
                out
            }
            Shape::Around(sides) => {
                let [low, high] = ends(sides);
                let r = high[1];
                [[low[0], -r, -r], [high[0], r, r]]
            }
            Shape::Half { .. } => return None,
        };
        Some(Solid { shapes, ends: box_ })
    }

    pub fn has(&self, p: P3) -> bool {
        self.shapes
            .iter()
            .fold(false, |is, (shape, how)| match how {
                How::New => shape.has(p),
                How::Keep => is && shape.has(p),
                How::Cut => is && !shape.has(p),
            })
    }

    /// The parts of the line through `p` along `way` that are inside.
    pub fn along(&self, p: P3, way: usize) -> Vec<Span> {
        let mut out: Vec<Span> = Vec::new();
        for (shape, how) in &self.shapes {
            let its = shape.along(p, way);
            out = match how {
                How::New => its,
                How::Keep => both(&out, &its, false),
                How::Cut => both(&out, &its, true),
            };
        }
        out
    }

    /// The part without what stands on the side of `sign` beyond `at`: what a section shows.
    pub fn without(&self, axis: usize, sign: f64, at: f64) -> Self {
        let mut out = self.clone();
        out.shapes.push((Shape::Half { axis, sign, at }, How::Cut));
        out
    }

    /// About its volume in mm³, from many lines through it: a thousandth off, and no more.
    pub fn volume(&self) -> f64 {
        const N: usize = 700;
        let [low, high] = self.ends;
        let step = [1, 2].map(|k| (high[k] - low[k]) / N as f64);
        let mut sum = 0.0;
        for i in 0..N {
            for k in 0..N {
                let y = low[1] + (i as f64 + 0.5) * step[0];
                let z = low[2] + (k as f64 + 0.5) * step[1];
                sum += self
                    .along([0.0, y, z], 0)
                    .iter()
                    .map(|s| s[1] - s[0])
                    .sum::<f64>();
            }
        }
        sum * step[0] * step[1]
    }
}
