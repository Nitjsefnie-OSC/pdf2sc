//! All that is drawn between the two ends of a dimension, however far from its line, and whether a slot, a pocket or a rectangle
//! of two given sides is there, or can be.
//! Provenance: port of `between`, `level`, `hides`, `shaped`, `apart` and `onArc` in `web/page/read-times.js`, of this repository.

use super::geometry::{along, box_of, cross, dot, minus};
use super::ground::{Ground, Round, Shape};
use super::pairs::Pair;
use crate::shapes::Point;
use std::collections::HashMap;
use std::f64::consts::{PI, TAU};

/// Points, as for a length.
pub const SLIP: f64 = 0.6;

/// Places along this dimension and across it.
pub struct Strip<'a> {
    pub ground: &'a Ground,
    p: Point,
    pub way: Point,
    pub long: f64,
    pub all: Vec<Shape>,
    /// The sides of the filled shapes, in places of the strip: they are lines too.
    pub sides: Vec<[Point; 2]>,
}

/// The sides of a filled shape, but not those of an arrow: it has three corners, or four and no two sides that go the same way.
fn sides_of(f: &[Point]) -> Vec<[Point; 2]> {
    let out: Vec<[Point; 2]> = (0..f.len()).map(|i| [f[i], f[(i + 1) % f.len()]]).collect();
    let level = |i: usize| {
        let [v, w] = [out[i], out[i + 2]].map(|[a, b]| minus(b, a));
        cross(v, w).abs() < 0.03 * v[0].hypot(v[1]) * w[0].hypot(w[1])
    };
    let kept = f.len() > 4 || (f.len() == 4 && (level(0) || level(1)));
    if kept { out } else { Vec::new() }
}

impl<'a> Strip<'a> {
    pub fn new(ground: &'a Ground, d: &Pair) -> Self {
        let mut out = Self {
            ground,
            p: d.p,
            way: minus(d.q, d.p).map(|v| v / d.long),
            long: d.long,
            all: Vec::new(),
            sides: Vec::new(),
        };
        let far = ground.width.max(ground.height);
        let corners = [
            [-1.0, -far],
            [d.long + 1.0, -far],
            [d.long + 1.0, far],
            [-1.0, far],
        ];
        let area = box_of(&corners.map(|[u, v]| out.at(u, v)));
        out.all = ground.near.within(area);
        let filled = ground.shapes.within(area).into_iter();
        let filled = filled.flat_map(|i| sides_of(&ground.fills[i]));
        let filled = filled.map(|side| side.map(|p| out.local(p))).collect();
        out.sides = filled;
        out
    }

    pub fn local(&self, p: Point) -> Point {
        let d = minus(p, self.p);
        [dot(d, self.way), cross(self.way, d)]
    }

    pub fn at(&self, u: f64, v: f64) -> Point {
        along(along(self.p, self.way, u), [-self.way[1], self.way[0]], v)
    }

    pub fn line(&self, i: usize) -> [Point; 2] {
        self.ground.lines[i].ends.map(|p| self.local(p))
    }

    /// The two ends of an arc and its outermost places along the dimension. A whole circle is no side.
    pub fn arc(&self, a: &Round) -> Vec<Point> {
        let mut out = a.ends.to_vec();
        if a.sweep <= 6.0 {
            let t = self.way[1].atan2(self.way[0]);
            let on = [t, t + PI].into_iter();
            let on = on.filter(|t| (t - a.from).rem_euclid(TAU) <= a.sweep);
            out.extend(on.map(|t| a.at(t)));
        }
        out.into_iter().map(|p| self.local(p)).collect()
    }
}

/// A line along the dimension, `v` across it. It can be drawn in pieces.
#[derive(Clone, Copy, Debug)]
pub struct Side {
    pub v: f64,
    pub from: f64,
    pub to: f64,
}

#[derive(Default)]
pub struct Sides {
    by: HashMap<i64, usize>,
    pub all: Vec<Side>,
}

fn key(v: f64) -> i64 {
    (v / SLIP + 0.5).floor() as i64
}

impl Sides {
    pub fn add(&mut self, v: f64, from: f64, to: f64) {
        let k = key(v);
        let old = [k - 1, k, k + 1].iter().find_map(|k| self.by.get(k));
        if let Some(i) = old {
            let side = &mut self.all[*i];
            (side.from, side.to) = (side.from.min(from), side.to.max(to));
        } else {
            self.by.insert(k, self.all.len());
            self.all.push(Side { v, from, to });
        }
    }

    /// Those that can be the one at this place across.
    pub fn near(&self, v: f64) -> impl Iterator<Item = &Side> {
        let k = key(v);
        let own = [k - 1, k, k + 1].into_iter();
        own.filter_map(|k| self.by.get(&k))
            .map(|i| &self.all[*i])
            .filter(move |s| (s.v - v).abs() < SLIP)
    }

    /// From the lowest on, those that reach over all of this part.
    pub fn over(&self, from: f64, to: f64) -> Vec<Side> {
        let mut out = self.all.clone();
        out.retain(|s| s.from <= from && s.to >= to);
        out.sort_by(|a, b| a.v.total_cmp(&b.v));
        out
    }
}

/// The pairs of these, given from the lowest on, that are so far from each other. Two sides closer than a line is thick can be
/// one here: that one counts as both.
pub fn apart(sides: &[Side], wide: f64) -> Vec<[usize; 2]> {
    let (mut out, mut i) = (Vec::new(), 0);
    for (last, s) in sides.iter().enumerate() {
        while s.v - sides[i].v > wide + 2.0 * SLIP {
            i += 1;
        }
        let near = (i..=last).take_while(|k| (s.v - sides[*k].v - wide).abs() < 2.0 * SLIP);
        out.extend(near.map(|k| [k, last]));
    }
    out
}

/// Does something that nobody looks into reach from one end of this dimension to the other, and is it so wide?
pub fn hides(strip: &Strip, wide: f64) -> bool {
    strip.ground.opaque.iter().any(|&[x0, y0, x1, y1]| {
        let corners = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
        let [from, low, to, high] = box_of(&corners.map(|p| strip.local(p)));
        from < 2.0 * SLIP && to > strip.long - 2.0 * SLIP && high - low > wide - 2.0 * SLIP
    })
}

/// An upright line at one end of the dimension.
struct Upright {
    end: bool,
    from: f64,
    to: f64,
}

/// Is there a slot, a pocket or a rectangle between the two ends of this dimension, `wide` points across? Its corners can be
/// round or cut, by up to half of its shorter side, so its longer sides are drawn at least between these corners.
pub fn shaped(strip: &Strip, wide: f64) -> bool {
    let long = strip.long;
    let (mut flat, mut upright) = (Sides::default(), Vec::new());
    let lines = strip.all.iter().filter_map(|shape| match shape {
        Shape::Line(i) => Some(strip.line(*i)),
        Shape::Arc(_) => None,
    });
    for [a, b] in lines.chain(strip.sides.iter().copied()) {
        let (from, to) = (a[0].min(b[0]), a[0].max(b[0]));
        if from < -SLIP || to > long + SLIP {
            continue;
        }
        if (a[1] - b[1]).abs() < 0.3 && to - from > SLIP {
            flat.add(a[1], from, to);
        } else if to - from < 0.3 && [0.0, long].iter().any(|u| (a[0] - u).abs() < SLIP) {
            upright.push(Upright {
                end: a[0] > long / 2.0,
                from: a[1].min(b[1]),
                to: a[1].max(b[1]),
            });
        }
    }
    let like = |a: f64, b: f64| (a - b).abs() < 2.0 * SLIP;
    let whole = |s: &&Upright| {
        let size = s.to - s.from;
        like(size, wide) || (wide > long && like(size, wide - long))
    };
    let corner = long.min(wide) / 2.0 + 2.0 * SLIP;
    let sides = if long > wide {
        flat.over(corner, long - corner)
    } else {
        flat.over(long / 2.0, long / 2.0)
    };
    // When the sides along the length are the shorter ones, both of the others have to be there too.
    let closed = |low: f64, high: f64| {
        [false, true].into_iter().all(|end| {
            let here = upright
                .iter()
                .filter(|s| s.end == end && s.to > low && s.from < high);
            let (mut starts, mut stops) = (false, false);
            for s in here {
                starts |= s.from <= low + corner;
                stops |= s.to >= high - corner;
            }
            starts && stops
        })
    };
    let ends: Vec<&Upright> = upright.iter().filter(whole).collect();
    apart(&sides, wide)
        .into_iter()
        .any(|[a, b]| long > wide || closed(sides[a].v, sides[b].v))
        || ends.iter().any(|a| {
            !a.end
                && ends
                    .iter()
                    .any(|b| b.end && like(a.from, b.from) && like(a.to, b.to))
        })
}
