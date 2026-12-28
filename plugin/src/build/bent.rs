//! The outer round of a bent wall (#108): it has the middle of the round inside of it, so its radius is how far that middle lies
//! from the outer side.
//! Provenance: original code; plane geometry. The lines of the page only say which round is meant, never how large it is.

use super::num::Num;
use super::page::{Arc, View, dist, near};
use super::places::{Round, Solver};
use super::{Res, Stop, measured, stop};
use crate::measure::tidy;
use std::f64::consts::TAU;

pub const OTHER_ROUND: &str = "a round that is not drawn as large as the wall makes it";

/// Radians: two rounds that turn by the same angles.
const SAME: f64 = 0.1;
/// Points, and of its radius: how far the drawn round may be off.
const SLIP: f64 = 0.3;
const SHARE: f64 = 0.02;

fn about(v: &View, arc: &Arc) -> String {
    format!("{}, {} in radius", v.called(), measured(arc.radius))
}

pub fn unsized_round(v: &View, arc: &Arc) -> Stop {
    stop("a round without a size", &about(v, arc))
}

/// The largest round with a size inside of this one, with the same middle and the same angles.
pub fn inside<'r>(arc: &Arc, rounds: &'r [Round]) -> Option<&'r Round> {
    let fits = |r: &&Round| {
        let by = (r.arc.from - arc.from).rem_euclid(TAU);
        !r.arc.whole()
            && r.arc.radius < arc.radius
            && dist(r.arc.centre, arc.centre) < SLIP
            && by.min(TAU - by) < SAME
            && near(r.arc.sweep, arc.sweep, SAME)
    };
    let found = rounds.iter().filter(fits);
    found.max_by(|a, b| a.arc.radius.total_cmp(&b.arc.radius))
}

impl Solver<'_> {
    /// How far the middle of an arc lies from a side that it runs into, when the sizes lead to both.
    fn beside_its_side(&self, view: usize, arc: &Arc) -> Option<Num> {
        self.sides_at(view, arc).into_iter().find_map(|(k, side)| {
            let (axis, side) = self.on(view, k, side);
            let (_, middle) = self.on(view, k, arc.centre[k]);
            let by = self.known(axis, middle)?.sub(self.known(axis, side)?);
            Some(by.times(by.value.signum()))
        })
    }

    /// Gives each of these arcs of a view its radius. Returns what is told about that.
    pub fn bent(&mut self, view: usize, open: &[Arc], rounds: &mut Vec<Round>) -> Res<Vec<String>> {
        let views = self.views;
        let v = &views[view];
        let mut told = Vec::new();
        for arc in open {
            let inner = inside(arc, rounds).cloned();
            let (Some(inner), Some(radius)) = (inner, self.beside_its_side(view, arc)) else {
                return Err(unsized_round(v, arc));
            };
            let drawn = inner.arc.radius * radius.value / inner.radius.value;
            if !near(drawn, arc.radius, SLIP.max(SHARE * arc.radius)) {
                let made = format!("{} is {} mm", radius.text(), tidy(radius.value, 3));
                let why = format!("{}, and {made}", about(v, arc));
                return Err(stop(OTHER_ROUND, &why));
            }
            let name = self.sizes[inner.given].name();
            let text = format!(
                "the outer round in {} has the middle of the round {name}, so its radius is {}",
                v.called(),
                radius.text()
            );
            if !told.contains(&text) {
                told.push(text);
            }
            let round = Round {
                arc: *arc,
                radius,
                given: inner.given,
            };
            self.touch(view, &round);
            self.radii.push((view, round.clone()));
            rounds.push(round);
            self.solve()?;
        }
        Ok(told)
    }
}
