//! Which size each circle and arc of the views has: its own, or that of an equal one with a count.
//! Provenance: original code, the same rules as tools/roundtrip/places.py of this repository.

use super::page::{Arc, P, circle, dist, near};
use super::places::{Round, Solver};
use super::unplaced::EQUAL;
use super::{Given, Res, measured, stop};
use crate::file::Kind;

/// Nobody says whether the size is for all of them: that is asked and never taken (#127).
pub const ONE_OF_MORE: &str = "a size at one of several equal rounds";

impl Solver<'_> {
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
            let fits = |g: &&(usize, usize)| near(v.arcs[g.0].radius, a.radius, EQUAL);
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
                let mut all: Vec<P> = Vec::new();
                for c in &v.arcs {
                    let equal = c.whole() == a.whole() && near(c.radius, a.radius, EQUAL);
                    if equal && all.iter().all(|p| dist(*p, c.centre) > 0.3) {
                        all.push(c.centre);
                    }
                }
                let many = format!("{} equal rounds in {}", all.len(), v.called());
                return Err(stop(ONE_OF_MORE, &format!("{}, {many}", s.name())));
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
