//! True places from the confirmed sizes: each line and middle of the views gets its place along x, y or z
//! only from them, walking from one to the next. The scale of the paper is never used for a size.
//! Provenance: original code, the same rules as tools/roundtrip/places.py of this repository.

use super::num::{Num, sizes_in};
use super::page::{Arc, P, View, circle, dist, near};
use super::sides::{place_on, runs};
use super::{Given, Res, Stop, measured, stop};
use crate::file::Kind;
use std::collections::BTreeSet;
use std::f64::consts::{FRAC_PI_2, TAU};

/// mm: two ways to one place may differ by this, from rounding on the sheet.
pub const AGREE: f64 = 0.004;

/// A circle or an arc of a view with its size.
#[derive(Clone)]
pub struct Round {
    pub arc: Arc,
    pub radius: Num,
    /// The size that it has.
    pub given: usize,
}

struct Step {
    from: usize,
    to: usize,
    by: Num,
}

#[derive(Default)]
struct Axis {
    /// Places on the page, counted from the lowest end of the part.
    marks: Vec<f64>,
    steps: Vec<Step>,
    at: Vec<Option<Num>>,
}

impl Axis {
    fn mark(&mut self, value: f64) -> usize {
        let known = self.marks.iter().position(|m| near(*m, value, 0.5));
        known.unwrap_or_else(|| {
            self.marks.push(value);
            self.marks.len() - 1
        })
    }

    /// All marks that the steps join to this one.
    fn joined(&self, start: usize) -> BTreeSet<usize> {
        let mut all = BTreeSet::from([start]);
        loop {
            let before = all.len();
            for s in &self.steps {
                if all.contains(&s.from) || all.contains(&s.to) {
                    all.extend([s.from, s.to]);
                }
            }
            if all.len() == before {
                return all;
            }
        }
    }

    /// Places are counted from the lowest one of those that belong together.
    fn solve(&mut self) -> Res<()> {
        self.at = vec![None; self.marks.len()];
        let heaps = (0..self.marks.len()).map(|i| self.joined(i));
        let Some(mine) = heaps.max_by_key(BTreeSet::len) else {
            return Ok(());
        };
        let low = mine
            .into_iter()
            .min_by(|a, b| self.marks[*a].total_cmp(&self.marks[*b]));
        self.at[low.unwrap_or(0)] = Some(Num::zero());
        loop {
            let mut grown = false;
            for s in &self.steps {
                match (&self.at[s.from], &self.at[s.to]) {
                    (Some(a), None) => (self.at[s.to], grown) = (Some(a.add(&s.by)), true),
                    (None, Some(b)) => (self.at[s.from], grown) = (Some(b.sub(&s.by)), true),
                    (Some(a), Some(b)) => {
                        let off = a.add(&s.by).sub(b);
                        if off.value.abs() > AGREE {
                            return Err(apart(&off));
                        }
                    }
                    (None, None) => {}
                }
            }
            if !grown {
                return Ok(());
            }
        }
    }
}

/// Two ways to one place that differ by `off`: the sizes on these ways are named.
pub fn apart(off: &Num) -> Stop {
    let all: BTreeSet<usize> = sizes_in(&off.text()).collect();
    let named: Vec<String> = all.iter().map(|i| format!("{{{i}}}")).collect();
    let by = crate::measure::tidy(off.value.abs(), 3);
    stop(
        "sizes that do not add up",
        &format!("{} differ by {by} mm", named.join(", ")),
    )
}

pub struct Solver<'a> {
    pub views: &'a [View],
    pub sizes: &'a [Given],
    axes: [Axis; 3],
    /// (number of the view, round) of the arcs whose size was read.
    pub radii: Vec<(usize, Round)>,
    /// The sizes of rounds that belong to an arc of a view.
    pub used: BTreeSet<usize>,
}

impl<'a> Solver<'a> {
    pub fn new(views: &'a [View], sizes: &'a [Given]) -> Res<Self> {
        let mut solver = Solver {
            views,
            sizes,
            axes: Default::default(),
            radii: Vec::new(),
            used: BTreeSet::new(),
        };
        for s in sizes {
            let (Kind::Length, &[p, q]) = (s.kind, s.points.as_slice()) else {
                continue;
            };
            let k = if near(p[1], q[1], 0.3) {
                0
            } else if near(p[0], q[0], 0.3) {
                1
            } else {
                return Err(stop("a length that lies aslant", &s.name()));
            };
            let view = solver
                .view_of(p, q, k)
                .ok_or_else(|| stop("a length that belongs to no view", &s.name()))?;
            let (axis, a) = solver.on(view, k, p[k]);
            let (_, b) = solver.on(view, k, q[k]);
            let by = s.num().times(if b > a { 1.0 } else { -1.0 });
            solver.step(axis, a, b, by);
        }
        Ok(solver)
    }

    fn step(&mut self, axis: usize, a: f64, b: f64, by: Num) {
        let axis = &mut self.axes[axis];
        let (from, to) = (axis.mark(a), axis.mark(b));
        axis.steps.push(Step { from, to, by });
    }

    /// A place on the page along the paper's x (k = 0) or y (k = 1) of a view: (axis, how far along it).
    pub fn on(&self, view: usize, k: usize, value: f64) -> (usize, f64) {
        place_on(&self.views[view], k, value)
    }

    /// The view that a length belongs to: both of its ends stand at a line or a middle of it.
    fn view_of(&self, p: P, q: P, k: usize) -> Option<usize> {
        let has = |v: &View, value: f64| {
            let straight = |(a, b): &(P, P)| near(a[k], b[k], 0.05) && near(a[k], value, 0.4);
            v.lines
                .iter()
                .chain(&v.dashed)
                .chain(&v.middles)
                .any(straight)
                || v.arcs.iter().any(|c| near(c.centre[k], value, 0.4))
                || v.lines
                    .iter()
                    .any(|(a, b)| near(a[k], value, 0.4) || near(b[k], value, 0.4))
        };
        let away = |v: &View| {
            let (low, high, at) = if k == 0 {
                (v.y0, v.y1, p[1])
            } else {
                (v.x0, v.x1, p[0])
            };
            (low - at).max(at - high).max(0.0)
        };
        let fits = (0..self.views.len())
            .filter(|i| has(&self.views[*i], p[k]) && has(&self.views[*i], q[k]));
        fits.min_by(|a, b| away(&self.views[*a]).total_cmp(&away(&self.views[*b])))
    }

    /// A round that runs smoothly into a straight side: its middle lies one radius beside it.
    pub fn touch(&mut self, view: usize, round: &Round) {
        let views = self.views;
        let c = &round.arc;
        for (a, b) in &views[view].lines {
            for k in 0..2 {
                if !near(a[k], b[k], 0.05) || !near((a[k] - c.centre[k]).abs(), c.radius, 0.3) {
                    continue;
                }
                let ends = c.ends();
                if ends
                    .iter()
                    .any(|e| dist(*e, *a) < 0.8 || dist(*e, *b) < 0.8)
                {
                    let (axis, side) = self.on(view, k, a[k]);
                    let (_, middle) = self.on(view, k, c.centre[k]);
                    let sign = if middle > side { 1.0 } else { -1.0 };
                    self.step(axis, side, middle, round.radius.times(sign));
                }
            }
        }
    }

    pub fn solve(&mut self) -> Res<()> {
        // Where no size runs along an axis, the part lies evenly about one middle, and that is the place to
        // count from. A round with another middle still has no size then.
        for (view, round) in &self.radii {
            for (k, at) in round.arc.centre.iter().enumerate() {
                let (axis, value) = place_on(&self.views[*view], k, *at);
                if self.axes[axis].marks.is_empty() {
                    self.axes[axis].mark(value);
                }
            }
        }
        self.axes.iter_mut().try_for_each(Axis::solve)
    }

    fn known(&self, axis: usize, value: f64) -> Option<&Num> {
        let axis = &self.axes[axis];
        let fits = |i: &usize| near(axis.marks[*i], value, 0.5);
        (0..axis.marks.len())
            .filter(fits)
            .find_map(|i| axis.at[i].as_ref())
    }

    /// The axis and the true place of a place on the page, when a size leads there.
    pub fn place(&self, view: usize, k: usize, on_page: f64) -> Res<(usize, Num)> {
        let (axis, value) = self.on(view, k, on_page);
        if let Some(at) = self.known(axis, value) {
            return Ok((axis, at.clone()));
        }
        for (v, round) in &self.radii {
            // The outermost point of a round: its middle and one radius.
            let c = &round.arc;
            for (j, sign) in [(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0)] {
                let angle = FRAC_PI_2 * (j as f64 + if sign > 0.0 { 0.0 } else { 2.0 });
                let (along, way) = runs(self.views[*v].role)[j];
                let there = self.on(*v, j, c.centre[j] + sign * c.radius).1;
                if along != axis
                    || (angle - c.from).rem_euclid(TAU) > c.sweep + 0.01
                    || !near(there, value, 0.5)
                {
                    continue;
                }
                if let Some(middle) = self.known(axis, self.on(*v, j, c.centre[j]).1) {
                    return Ok((axis, middle.add(&round.radius.times(sign * way))));
                }
            }
        }
        let v = &self.views[view];
        let from = if k == 0 { v.x0 } else { v.y0 };
        let side = ["its left end", "its upper end"][k];
        let away = measured((on_page - from).abs());
        Err(stop(
            "a place without a size",
            &format!("{}, {away} from {side}", v.called()),
        ))
    }

    /// The size of each circle and arc of a view.
    pub fn round_sizes(&mut self, view: usize) -> Res<Vec<Round>> {
        let views = self.views;
        let v = &views[view];
        let mut given: Vec<(usize, usize)> = Vec::new(); // (arc, size)
        for (i, s) in self.sizes.iter().enumerate() {
            if !matches!(s.kind, Kind::Diameter | Kind::Radius) {
                continue;
            }
            let Some((centre, r)) = circle(&s.points) else {
                continue;
            };
            let fits = |a: &&Arc| dist(a.centre, centre) < 1.0 && near(a.radius, r, 1.0);
            if let Some(arc) = v.arcs.iter().find(fits) {
                self.used.insert(i);
                given.push((arc.id, i));
            }
        }
        let like = |a: usize, b: usize| {
            let (a, b) = (&self.sizes[a], &self.sizes[b]);
            let deep = |s: &Given| s.depth.as_ref().map(|d| d.value);
            a.kind == b.kind
                && a.value == b.value
                && a.through == b.through
                && a.other == b.other
                && deep(a) == deep(b)
        };
        let at = |a: &Arc| {
            let what = if a.whole() { "diameter" } else { "radius" };
            let by = if a.whole() { 2.0 } else { 1.0 };
            format!("{}, {} in {what}", v.called(), measured(a.radius * by))
        };
        let mut out: Vec<Round> = Vec::new();
        let mut found: Vec<(usize, Vec<P>)> = Vec::new();
        for a in &v.arcs {
            let fits = |g: &&(usize, usize)| near(v.arcs[g.0].radius, a.radius, 0.12);
            let fits: Vec<(usize, usize)> = given.iter().filter(fits).copied().collect();
            let own: Vec<(usize, usize)> = fits.iter().filter(|g| g.0 == a.id).copied().collect();
            let same = if own.is_empty() { fits } else { own };
            let Some(&(arc, size)) = same.first() else {
                let rule = if a.whole() {
                    "a circle without a size"
                } else {
                    "a round without a size"
                };
                return Err(stop(rule, &at(a)));
            };
            if let Some(other) = same.iter().find(|g| !like(g.1, size)) {
                let both = [self.sizes[size].name(), self.sizes[other.1].name()].join(" and ");
                return Err(stop("two sizes for one round", &both));
            }
            let s = &self.sizes[size];
            // Two arcs of one circle share its size.
            if arc != a.id && s.count < 2 && dist(v.arcs[arc].centre, a.centre) > 0.3 {
                return Err(stop("a round without a size", &at(a)));
            }
            let i = found.iter().position(|f| like(f.0, size));
            let i = i.unwrap_or_else(|| {
                found.push((size, Vec::new()));
                found.len() - 1
            });
            if found[i].1.iter().all(|p| dist(a.centre, *p) > 0.3) {
                found[i].1.push(a.centre);
            }
            let by = if s.kind == Kind::Diameter { 0.5 } else { 1.0 };
            let round = Round {
                arc: *a,
                radius: s.num().times(by),
                given: size,
            };
            self.radii.push((view, round.clone()));
            out.push(round);
        }
        for (size, spots) in found {
            let all = given.iter().filter(|g| like(g.1, size));
            let said: u32 = all.map(|g| self.sizes[g.1].count).sum();
            if said as usize != spots.len() {
                let name = self.sizes[size].name();
                let about = format!(
                    "{name}: {said} times, and {} in {}",
                    spots.len(),
                    v.called()
                );
                return Err(stop(
                    "a round size that counts more or fewer rounds than the view shows",
                    &about,
                ));
            }
        }
        Ok(out)
    }

    /// Every length has to lead to a place that the part goes by, or say once more how far two of them are apart.
    pub fn all_reached(&self) -> Res<()> {
        for axis in &self.axes {
            let lost = |s: &&Step| axis.at[s.from].is_none() || axis.at[s.to].is_none();
            if let Some(step) = axis.steps.iter().find(lost) {
                let by = step.by.text();
                let names = sizes_in(&by).map(|i| format!("{{{i}}}"));
                let names: Vec<String> = names.collect();
                return Err(stop(
                    "a size that no place of the part goes by",
                    &names.join(", "),
                ));
            }
        }
        Ok(())
    }

    /// Every diameter and radius has to belong to a round that is seen.
    pub fn all_used(&self) -> Res<()> {
        let round = |s: &Given| matches!(s.kind, Kind::Diameter | Kind::Radius);
        let left = |(i, s): &(usize, &Given)| round(s) && !self.used.contains(i);
        match self.sizes.iter().enumerate().find(left) {
            None => Ok(()),
            Some((_, s)) => Err(stop(
                "a diameter or radius of a round that only dashed lines show",
                &s.name(),
            )),
        }
    }
}
