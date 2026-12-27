//! Works out a flat outline and the middles of its holes from the sizes: corners that a level or upright edge joins share a
//! place, each size ties two places together, and a slope ties them by its length and its angle. The page only says on
//! which side a corner lies.
//! Provenance: original code, the same rules as web/page/flat-solve.js of this repository; school geometry.

use super::num::Num;
use super::page::P;
use std::collections::BTreeMap;

/// Points of the page: two places that are one. The web page puts equal ones exactly on each other.
pub const ONE: f64 = 0.05;

/// A number, and how far the rounding of the sizes in it can move it. A length in mm, or an angle in degrees.
#[derive(Clone, Debug)]
pub struct Known {
    pub num: Num,
    pub slack: f64,
}

impl Known {
    fn plain(value: f64) -> Self {
        let num = Num::plain(value);
        Known { num, slack: 0.0 }
    }

    fn add(&self, other: &Known) -> Known {
        let slack = self.slack + other.slack;
        let num = self.num.add(&other.num);
        Known { num, slack }
    }

    fn sub(&self, other: &Known) -> Known {
        let slack = self.slack + other.slack;
        let num = self.num.sub(&other.num);
        Known { num, slack }
    }

    fn times(&self, by: f64) -> Known {
        let slack = self.slack * by.abs();
        let num = self.num.times(by);
        Known { num, slack }
    }

    pub fn size(&self) -> Known {
        self.times(if self.num.value < 0.0 { -1.0 } else { 1.0 })
    }

    fn at_angle(&self, what: Trig, angle: &Known) -> Known {
        let (long, a) = (self.num.value, angle.num.value.to_radians());
        let by = angle.slack.to_radians();
        let slack = match what {
            Trig::Cos => self.slack + (long * a.sin()).abs() * by,
            Trig::Sin => self.slack + (long * a.cos()).abs() * by,
            Trig::Tan => self.slack * a.tan() + long / a.cos().powi(2) * by,
            Trig::Cot => self.slack / a.tan() + long / a.sin().powi(2) * by,
        };
        let degrees = angle.num.degrees();
        let num = match what {
            Trig::Cos => self.num.by(&format!("* cos({degrees})"), a.cos()),
            Trig::Sin => self.num.by(&format!("* sin({degrees})"), a.sin()),
            Trig::Tan => self.num.by(&format!("* tan({degrees})"), a.tan()),
            Trig::Cot => self.num.by(&format!("/ tan({degrees})"), 1.0 / a.tan()),
        };
        Known { num, slack }
    }

    /// The third side of a triangle with a right angle, from its longest side and another; none when there is no such one.
    fn leg(&self, other: &Known) -> Option<Known> {
        let num = Num::root(&[(1.0, &self.num), (-1.0, &other.num)]);
        let moved = self.num.value * self.slack + other.num.value * other.slack;
        (num.value > 0.0).then(|| Known {
            slack: moved / num.value,
            num,
        })
    }
}

#[derive(Clone, Copy)]
enum Trig {
    Cos,
    Sin,
    Tan,
    Cot,
}

/// How an edge lies on the page.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Lay {
    Level,
    Upright,
    Slope,
}

/// What a size measures.
#[derive(Clone, Debug)]
pub enum Tie {
    /// Along the paper's x or y, from one level to the next one, to the right or down.
    Level(usize, usize, usize),
    /// From corner to corner.
    Slant(usize, usize),
    /// From the first edge clockwise to the second one, and how far that is on the page, in degrees.
    Angle(usize, usize, f64),
}

struct Edge {
    from: usize,
    to: usize,
    by: Known,
}

/// The corners of the outline, clockwise or not, then the middles of the holes, and what is known about them.
pub struct Net {
    pub corners: Vec<P>,
    /// How many of them are corners.
    pub sides: usize,
    lays: Vec<Lay>,
    /// For x and y: the level of each corner, and where each level lies on the page.
    levels: [Vec<usize>; 2],
    at: [Vec<f64>; 2],
    edges: [Vec<Edge>; 2],
    slants: BTreeMap<(usize, usize), Option<Known>>,
    angles: Vec<(usize, usize, Known)>,
    ways: Vec<Option<Known>>,
}

fn pair(a: usize, b: usize) -> (usize, usize) {
    (a.min(b), a.max(b))
}

impl Net {
    pub fn new(mut corners: Vec<P>, holes: &[P]) -> Self {
        let n = corners.len();
        let lays: Vec<Lay> = (0..n)
            .map(|i| {
                let (a, b) = (corners[i], corners[(i + 1) % n]);
                match ((a[1] - b[1]).abs() < ONE, (a[0] - b[0]).abs() < ONE) {
                    (true, _) => Lay::Level,
                    (_, true) => Lay::Upright,
                    _ => Lay::Slope,
                }
            })
            .collect();
        corners.extend(holes);
        let mut levels = [Vec::new(), Vec::new()];
        let mut at = [Vec::<f64>::new(), Vec::new()];
        for k in 0..2 {
            for p in &corners {
                let known = at[k].iter().position(|v| (v - p[k]).abs() < ONE);
                levels[k].push(known.unwrap_or(at[k].len()));
                if known.is_none() {
                    at[k].push(p[k]);
                }
            }
        }
        let way = |lay: &Lay| match lay {
            Lay::Level => Some(Known::plain(0.0)),
            Lay::Upright => Some(Known::plain(90.0)),
            Lay::Slope => None,
        };
        let slopes = (0..n).filter(|i| lays[*i] == Lay::Slope);
        Net {
            ways: lays.iter().map(way).collect(),
            slants: slopes.map(|i| (pair(i, (i + 1) % n), None)).collect(),
            corners,
            sides: n,
            lays,
            levels,
            at,
            edges: [Vec::new(), Vec::new()],
            angles: Vec::new(),
        }
    }

    /// What a size with these points measures: none when its points are at no corner or edge.
    pub fn tie(&self, points: &[P]) -> Option<Tie> {
        if let &[c, p, q] = points {
            let (i, k) = (self.edge_at(c, p)?, self.edge_at(c, q)?);
            let turn = |e: P| (e[1] - c[1]).atan2(e[0] - c[0]).to_degrees();
            return (i != k).then(|| Tie::Angle(i, k, (turn(q) - turn(p)).rem_euclid(360.0)));
        }
        let &[p, q] = points else { return None };
        for k in 0..2 {
            if (p[1 - k] - q[1 - k]).abs() >= ONE {
                continue;
            }
            let level = |e: P| self.at[k].iter().position(|v| (v - e[k]).abs() < ONE);
            let (a, b) = (level(p)?, level(q)?);
            let (from, to) = if p[k] < q[k] { (a, b) } else { (b, a) };
            return (a != b).then_some(Tie::Level(k, from, to));
        }
        let corner = |e: P| {
            let near = |c: &P| (c[0] - e[0]).abs() < ONE && (c[1] - e[1]).abs() < ONE;
            self.corners.iter().position(near)
        };
        Some(Tie::Slant(corner(p)?, corner(q)?))
    }

    /// The edge that runs along from c to p: of those in one line the one nearest to p.
    fn edge_at(&self, c: P, p: P) -> Option<usize> {
        let n = self.sides;
        let mut best: Option<(f64, usize)> = None;
        for i in 0..n {
            let (a, b) = (self.corners[i], self.corners[(i + 1) % n]);
            let long = (b[0] - a[0]).hypot(b[1] - a[1]);
            let way = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
            let off = |e: P| ((e[0] - a[0]) * way[1] - (e[1] - a[1]) * way[0]).abs();
            if off(c) > 0.5 || off(p) > 0.5 {
                continue;
            }
            let on = (p[0] - a[0]) * way[0] + (p[1] - a[1]) * way[1];
            let beyond = (-on).max(on - long).max(0.0);
            if best.is_none_or(|(least, _)| beyond < least) {
                best = Some((beyond, i));
            }
        }
        best.map(|(_, i)| i)
    }

    /// Takes the sizes in, in the order of the file, and follows what they say until nothing new comes.
    pub fn follow(&mut self, sizes: &[(Tie, Known)]) {
        for (tie, by) in sizes {
            match *tie {
                Tie::Level(k, from, to) if self.way(k, from, to).is_none() => {
                    let by = by.clone();
                    self.edges[k].push(Edge { from, to, by });
                }
                Tie::Level(..) => {}
                Tie::Slant(a, b) => {
                    let known = self.slants.entry(pair(a, b)).or_default();
                    known.get_or_insert_with(|| by.clone());
                }
                Tie::Angle(i, k, _) => self.angles.push((i, k, by.clone())),
            }
        }
        while self.step() {}
    }

    /// From one level to another as a sum of sizes, over as few of them as can be.
    fn way(&self, k: usize, from: usize, to: usize) -> Option<Known> {
        let mut came: Vec<(usize, Known)> = vec![(from, Known::plain(0.0))];
        let mut i = 0;
        while let Some((at, sum)) = came.get(i).cloned() {
            if at == to {
                return Some(sum);
            }
            for e in &self.edges[k] {
                let (next, sum) = if e.from == at {
                    (e.to, sum.add(&e.by))
                } else if e.to == at {
                    (e.from, sum.sub(&e.by))
                } else {
                    continue;
                };
                if came.iter().all(|(known, _)| *known != next) {
                    came.push((next, sum));
                }
            }
            i += 1;
        }
        None
    }

    fn between(&self, k: usize, a: usize, b: usize) -> Option<Known> {
        self.way(k, self.levels[k][a], self.levels[k][b])
    }

    /// The angle of a slope to the level, 0 to 90 degrees, when an angle of the drawing gives it.
    fn tilt(&self, a: usize, b: usize) -> Option<Known> {
        let n = self.sides;
        let side = (0..n).find(|i| pair(*i, (*i + 1) % n) == (a, b))?;
        let way = self.ways[side].as_ref()?;
        let halves = 180.0 * (way.num.value / 180.0).floor();
        Some(if way.num.value - halves <= 90.0 {
            way.sub(&Known::plain(halves))
        } else {
            Known::plain(180.0 + halves).sub(way)
        })
    }

    /// One more thing that follows; false when nothing does.
    fn step(&mut self) -> bool {
        for (i, k, by) in &self.angles {
            let next = match (&self.ways[*i], &self.ways[*k]) {
                (Some(way), None) => (*k, way.add(by)),
                (None, Some(way)) => (*i, way.sub(by)),
                _ => continue,
            };
            self.ways[next.0] = Some(next.1);
            return true;
        }
        let mut found = Vec::new();
        for (&(a, b), long) in &self.slants {
            let [dx, dy] = [0, 1].map(|k| self.between(k, a, b));
            if dx.is_some() && dy.is_some() {
                continue;
            }
            let tilt = self.tilt(a, b);
            let [level, upright] = [&dx, &dy].map(|d| d.as_ref().map(Known::size));
            let gives = match (&tilt, long, &level, &upright) {
                (Some(t), Some(l), ..) => [
                    Some(l.at_angle(Trig::Cos, t)),
                    Some(l.at_angle(Trig::Sin, t)),
                ],
                (Some(t), _, Some(d), _) => [None, Some(d.at_angle(Trig::Tan, t))],
                (Some(t), _, _, Some(d)) => [Some(d.at_angle(Trig::Cot, t)), None],
                (_, Some(l), Some(d), _) => [None, l.leg(d)],
                (_, Some(l), _, Some(d)) => [l.leg(d), None],
                _ => continue,
            };
            for (k, by) in gives.into_iter().enumerate() {
                if let (Some(by), true) = (by, [&dx, &dy][k].is_none()) {
                    let [from, to] = [a, b].map(|c| self.levels[k][c]);
                    let ahead = self.at[k][to] > self.at[k][from];
                    let by = by.times(if ahead { 1.0 } else { -1.0 });
                    found.push((k, Edge { from, to, by }));
                }
            }
            if !found.is_empty() {
                break;
            }
        }
        let more = !found.is_empty();
        for (k, edge) in found {
            self.edges[k].push(edge);
        }
        more
    }

    /// The corners in true size, to the right and up from the lowest and leftmost place; or the first corner that no size
    /// fixes, and along which of the paper's ways.
    pub fn places(&self) -> Result<Vec<[Num; 2]>, (usize, usize)> {
        let mut out = vec![[Num::zero(), Num::zero()]; self.corners.len()];
        for k in 0..2 {
            let mut all = Vec::new();
            for l in 0..self.at[k].len() {
                let by = self.way(k, 0, l);
                all.push(by.ok_or((self.corner_on(k, l), k))?.num.value);
            }
            // To the right from the least place, and up from the greatest one, which is the lowest on the paper.
            let sign = if k == 0 { 1.0 } else { -1.0 };
            let first = (0..all.len()).min_by(|a, b| (sign * all[*a]).total_cmp(&(sign * all[*b])));
            for (corner, place) in out.iter_mut().enumerate() {
                let (from, to) = (first.unwrap_or(0), self.levels[k][corner]);
                let ends = if k == 0 { (from, to) } else { (to, from) };
                place[k] = self.way(k, ends.0, ends.1).ok_or((corner, k))?.num;
            }
        }
        Ok(out)
    }

    /// A corner on a level.
    pub fn corner_on(&self, k: usize, level: usize) -> usize {
        let on = self.levels[k].iter().position(|l| *l == level);
        on.unwrap_or(0)
    }

    /// How a tie measures in true corners, in mm or degrees.
    pub fn measured(&self, tie: &Tie, corners: &[P]) -> f64 {
        let n = self.sides;
        match *tie {
            Tie::Level(k, from, to) => {
                let ends = [from, to].map(|l| corners[self.corner_on(k, l)][k]);
                (ends[1] - ends[0]).abs()
            }
            Tie::Slant(a, b) => super::page::dist(corners[a], corners[b]),
            Tie::Angle(i, k, sweep) => {
                // The corners go up, the paper goes down.
                let way = |i: usize| {
                    let (a, b) = (corners[i], corners[(i + 1) % n]);
                    -(b[1] - a[1]).atan2(b[0] - a[0]).to_degrees()
                };
                let turn = way(k) - way(i);
                turn + 180.0 * ((sweep - turn) / 180.0).round()
            }
        }
    }

    /// How far the rounding of the other sizes can move what this tie measures: that of the way they give it.
    pub fn slack(&self, tie: &Tie) -> f64 {
        let along = |k: usize, a: usize, b: usize| self.between(k, a, b).map_or(0.0, |w| w.slack);
        match *tie {
            Tie::Level(k, from, to) => self.way(k, from, to).map_or(0.0, |w| w.slack),
            Tie::Slant(a, b) => along(0, a, b) + along(1, a, b),
            Tie::Angle(i, k, _) => {
                let n = self.sides;
                let of = |i: usize| match self.lays[i] {
                    Lay::Slope => {
                        let (a, b) = (i, (i + 1) % n);
                        let [dx, dy] = [0, 1].map(|k| self.between(k, a, b));
                        let long = dx.zip(dy).map(|(x, y)| x.num.value.hypot(y.num.value));
                        let off = along(0, a, b) + along(1, a, b);
                        long.map_or(0.0, |long| (off / long).to_degrees())
                    }
                    _ => 0.0,
                };
                of(i) + of(k)
            }
        }
    }
}
