//! Straight lines and circles from the thinned lines of a picture, each with how heavy it is drawn. Pieces in one line that are as
//! heavy are put together, and so are round pieces of one circle.
//! Provenance: port of `joined` and `rounded` in `web/page/scan-lines.js`, of this repository; how heavy a line is, is original code.

use super::closed::closed;
use super::fit::{Circle, Sums, cross, dot, minus};
use super::grey::{Grey, Ink};
use super::split::split;
use super::thin::Chain;
use crate::shapes::{Point, distance};
use std::f64::consts::TAU;

/// Two weights are of one kind of line when they differ by less than this.
pub const ALIKE: f64 = 1.45;
/// More lines than this are no drawing of a part, and to put them together would take minutes.
const MOST: usize = 6000;

#[derive(Clone, Debug)]
pub struct Stroke {
    pub a: Point,
    pub b: Point,
    /// How much ink lies across it: a black line of three pixels weighs 3. None: too short to say.
    pub weight: Option<f64>,
    sums: Sums,
}

#[derive(Clone, Debug)]
pub struct Bow {
    pub circle: Circle,
    pub from: f64,
    pub sweep: f64,
    pub weight: Option<f64>,
}

impl Stroke {
    pub fn long(&self) -> f64 {
        distance(self.a, self.b)
    }

    /// The middle of all its pixels.
    pub fn middle(&self) -> Point {
        self.sums.line().0
    }

    pub fn way(&self) -> Point {
        let long = self.long().max(1e-9);
        minus(self.b, self.a).map(|v| v / long)
    }
}

impl Bow {
    pub fn is_whole(&self) -> bool {
        self.sweep > TAU - 1e-6
    }

    pub fn at(&self, share: f64) -> Point {
        self.circle.at(self.from + share * self.sweep)
    }
}

/// How dark the ink is and how far it reaches across a line at one place, up to `reach` pixels to each side.
fn across(pic: &Grey, paper: f64, at: Point, normal: Point, reach: f64) -> f64 {
    let dark = |s: f64| {
        let g = pic.between(at[0] + normal[0] * s, at[1] + normal[1] * s);
        ((paper - g) / paper).max(0.0)
    };
    let mut sum = dark(0.0);
    for side in [-1.0, 1.0] {
        let mut s = 0.5;
        while s <= reach {
            let v = dark(side * s);
            if v < 0.06 {
                break;
            }
            sum += v;
            s += 0.5;
        }
    }
    sum / 2.0
}

fn median(mut all: Vec<f64>) -> Option<f64> {
    all.sort_by(f64::total_cmp);
    all.get(all.len() / 2).copied()
}

/// `on`: places on the line with the way across it there.
fn weigh(pic: &Grey, paper: f64, reach: f64, on: &[(Point, Point)]) -> Option<f64> {
    if on.len() < 5 {
        return None;
    }
    let step = (on.len() / 40).max(1);
    // Its ends lie on other lines.
    let inner = &on[on.len() / 8..on.len() - on.len() / 8];
    let all = inner.iter().step_by(step);
    median(
        all.map(|(p, n)| across(pic, paper, *p, *n, reach))
            .collect(),
    )
}

pub fn alike(a: Option<f64>, b: Option<f64>) -> bool {
    let (Some(a), Some(b)) = (a, b) else {
        return true;
    };
    a.max(b) < ALIKE * a.min(b)
}

pub struct Sight<'a> {
    pub pic: &'a Grey,
    pub ink: &'a Ink,
    pub paper: f64,
    /// The height of the letters: everything is measured by it.
    pub cap: f64,
}

pub struct Found {
    pub strokes: Vec<Stroke>,
    pub bows: Vec<Bow>,
}

impl Sight<'_> {
    pub fn slip(&self) -> f64 {
        0.9 + 0.03 * self.cap
    }

    pub fn weigh_line(&self, a: Point, b: Point) -> Option<f64> {
        let long = distance(a, b);
        let way = minus(b, a).map(|v| v / long.max(1e-9));
        let n = long.floor() as usize;
        let on = (0..=n).map(|i| {
            let p = [0, 1].map(|k| a[k] + way[k] * i as f64);
            (p, [-way[1], way[0]])
        });
        let on: Vec<_> = on.collect();
        weigh(self.pic, self.paper, 0.6 * self.cap, &on)
    }

    fn weigh_bow(&self, c: &Circle, points: &[Point]) -> Option<f64> {
        let on = points.iter().map(|p| {
            let out = minus(*p, c.centre);
            let long = out[0].hypot(out[1]).max(1e-9);
            let way = out.map(|v| v / long);
            ([0, 1].map(|k| c.centre[k] + way[k] * c.radius), way)
        });
        let on: Vec<_> = on.collect();
        weigh(self.pic, self.paper, 0.6 * self.cap, &on)
    }

    /// All lines and circles. None: far too many.
    pub fn lines_of(&self, chains: &[Chain]) -> Option<Found> {
        let cap = self.cap;
        let least = (0.45 * cap) as usize;
        let (mut straight, mut round) = (Vec::new(), Vec::new());
        for c in chains {
            // A short run with a free end grows out of the corner of a thick line or of an arrow: it is no line of its own.
            let one_free = c.open[0] != c.open[1];
            if one_free && (c.points.len() as f64) < 0.28 * cap {
                continue;
            }
            for part in split(&c.points, 0.42 + 0.008 * cap, least) {
                let points = &c.points[part.from..part.to];
                match part.round {
                    Some(circle) => round.push((circle, points.to_vec())),
                    None => straight.push(points),
                }
            }
        }
        if straight.len() + round.len() > 3 * MOST {
            return None;
        }
        let mut bows = self.rounded(round);
        let slip = self.slip();
        let lies = |p: &[Point]| {
            let some = [p[0], p[p.len() / 2], p[p.len() - 1]];
            (p.len() as f64) < 1.2 * cap
                && bows
                    .iter()
                    .any(|c| c.is_whole() && c.circle.worst(&some) < slip)
        };
        let strokes = straight.into_iter().filter(|p| !lies(p)).map(|p| {
            let (a, b) = (p[0], p[p.len() - 1]);
            Stroke {
                a,
                b,
                weight: (distance(a, b) > 0.35 * cap)
                    .then(|| self.weigh_line(a, b))
                    .flatten(),
                sums: Sums::of(p),
            }
        });
        let mut strokes: Vec<Stroke> = strokes.collect();
        if strokes.len() > MOST {
            return None;
        }
        // A piece can come before what it touches has grown up to it, so it is done until nothing changes.
        for _ in 0..5 {
            let before = strokes.len();
            strokes = joined(strokes, slip, 0.24 * cap);
            if strokes.len() == before {
                break;
            }
        }
        absorbed(&mut strokes, &mut bows, slip);
        closed(&mut strokes, &mut bows, self.ink, slip);
        strokes.retain(|s| s.long() > 0.2 * cap);
        for s in &mut strokes {
            s.weight = self.weigh_line(s.a, s.b).or(s.weight);
        }
        Some(Found { strokes, bows })
    }

    /// Round pieces with the same middle and radius become one circle or arc.
    fn rounded(&self, mut round: Vec<(Circle, Vec<Point>)>) -> Vec<Bow> {
        let cap = self.cap;
        round.sort_by_key(|r| std::cmp::Reverse(r.1.len()));
        let mut groups: Vec<(Circle, Vec<Point>, Option<f64>)> = Vec::new();
        for (circle, points) in round {
            let weight = self.weigh_bow(&circle, &points);
            // A short arc alone says little about its circle; both together have to lie on one.
            let mut best: Option<(f64, usize, Circle)> = None;
            for (k, (g, its, w)) in groups.iter().enumerate() {
                if !alike(*w, weight) || g.worst(&points) > 2.0 + 0.1 * g.radius {
                    continue;
                }
                let both = [its.as_slice(), &points].concat();
                let Some(c) = Circle::through(&both) else {
                    continue;
                };
                let off = c.worst(&both);
                let may = 1.2 + (0.004 * c.radius).min(0.05 * cap) + 0.02 * cap;
                if off < may && best.is_none_or(|b| off < b.0) {
                    best = Some((off, k, c));
                }
            }
            match best {
                Some((_, k, c)) => {
                    groups[k].0 = c;
                    groups[k].1.extend(points);
                }
                None => groups.push((circle, points, weight)),
            }
        }
        let bows = groups.into_iter();
        bows.filter_map(|(c, points, _)| self.bow(c, points))
            .collect()
    }

    fn bow(&self, circle: Circle, points: Vec<Point>) -> Option<Bow> {
        let weight = self.weigh_bow(&circle, &points);
        let n = (TAU * circle.radius).round().max(24.0);
        let hits = (0..n as usize).filter(|i| {
            let p = circle.at(TAU * *i as f64 / n);
            self.ink.near(p[0], p[1])
        });
        let share = hits.count() as f64 / n;
        let many = points.len() as f64;
        if share > 0.9 && many > 0.45 * n {
            return Some(Bow {
                circle,
                from: 0.0,
                sweep: TAU,
                weight,
            });
        }
        // The part of the circle that its own points cover, without its largest gap.
        let mut at: Vec<f64> = points.iter().map(|p| circle.angle(*p)).collect();
        at.sort_by(f64::total_cmp);
        let (first, last) = (*at.first()?, *at.last()?);
        let (mut gap, mut from) = (first + TAU - last, first);
        for pair in at.windows(2) {
            if pair[1] - pair[0] > gap {
                (gap, from) = (pair[1] - pair[0], pair[1]);
            }
        }
        let sweep = TAU - gap;
        let long = sweep * circle.radius;
        if long < 0.4 * self.cap || many < 0.3 * long {
            return None;
        }
        Some(Bow {
            circle,
            from,
            sweep,
            weight,
        })
    }
}

/// Where a line begins and ends along the way of its own fit.
struct Reach {
    at: Point,
    way: Point,
    s: [f64; 2],
}

impl Reach {
    fn of(l: &Stroke) -> Self {
        let (at, way) = l.sums.line();
        let on = |p: Point| dot(minus(p, at), way);
        let (s, t) = (on(l.a), on(l.b));
        Reach {
            at,
            way,
            s: [s.min(t), s.max(t)],
        }
    }

    fn off(&self, p: Point) -> f64 {
        cross(self.way, minus(p, self.at)).abs()
    }

    fn end(&self, s: f64) -> Point {
        [0, 1].map(|k| self.at[k] + self.way[k] * s)
    }
}

/// Pieces that lie in one straight line, and are as heavy, become one line.
fn joined(mut all: Vec<Stroke>, slip: f64, gap: f64) -> Vec<Stroke> {
    all.sort_by(|a, b| b.long().total_cmp(&a.long()));
    let mut out: Vec<(Stroke, Reach)> = Vec::new();
    for p in all {
        let mine = (p.long() > 12.0 * slip).then(|| p.sums.line().1);
        let mut best: Option<(f64, usize, [f64; 2])> = None;
        for (k, (l, r)) in out.iter().enumerate() {
            let on = [p.a, p.b].map(|q| dot(minus(q, r.at), r.way));
            let t = [on[0].min(on[1]), on[0].max(on[1])];
            if (t[0] - r.s[1]).max(r.s[0] - t[1]) > gap {
                continue;
            }
            let off = r.off(p.a).max(r.off(p.b));
            let bent = mine.is_some_and(|m| cross(r.way, m).abs() > 0.06);
            // A piece between two others that is too short to be weighed lies in the line all the same.
            if off > 1.4 * slip || bent || !alike(l.weight, p.weight) {
                continue;
            }
            if best.is_none_or(|b| off < b.0) {
                best = Some((off, k, t));
            }
        }
        match best {
            Some((_, k, t)) => {
                let (l, r) = &mut out[k];
                let (low, high) = (r.s[0].min(t[0]), r.s[1].max(t[1]));
                (l.a, l.b) = (r.end(low), r.end(high));
                l.sums = l.sums.and(&p.sums);
                l.weight = l.weight.or(p.weight);
                *r = Reach::of(l);
            }
            None => {
                let r = Reach::of(&p);
                out.push((p, r));
            }
        }
    }
    let out = out.into_iter().map(|(l, r)| Stroke {
        a: r.end(r.s[0]),
        b: r.end(r.s[1]),
        ..l
    });
    out.collect()
}

/// Short straight pieces that lie on the circle of an arc, right at its end, are more of it: where other lines touch it, it falls
/// into pieces that are too short to be round.
fn absorbed(strokes: &mut Vec<Stroke>, bows: &mut [Bow], slip: f64) {
    for b in bows.iter_mut().filter(|b| !b.is_whole()) {
        loop {
            let near = |s: &Stroke| {
                let c = &b.circle;
                let middle = [0, 1].map(|k| (s.a[k] + s.b[k]) / 2.0);
                let on = c.worst(&[s.a, middle, s.b]) < slip && s.long() < 1.2 * c.radius;
                if !on || !alike(s.weight, b.weight) {
                    return None;
                }
                // From the start of the arc on, once around.
                let turn = |p: Point| (c.angle(p) - b.from).rem_euclid(TAU);
                let (p, q) = (turn(s.a), turn(s.b));
                let (low, high) = (p.min(q), p.max(q));
                let gap = 3.0 * slip / c.radius;
                if high - low > 3.0 {
                    return None;
                }
                if low <= b.sweep + gap {
                    return Some([0.0, b.sweep.max(high)]);
                }
                (high >= TAU - gap).then_some([TAU - low, b.sweep])
            };
            let Some((k, [before, after])) = strokes
                .iter()
                .enumerate()
                .find_map(|(k, s)| Some((k, near(s)?)))
            else {
                break;
            };
            strokes.remove(k);
            b.from -= before;
            b.sweep = before + after;
            if b.sweep > TAU - 6.0 * slip / b.circle.radius {
                b.sweep = TAU;
                break;
            }
        }
    }
}
