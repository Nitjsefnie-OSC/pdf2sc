//! What stops a hole before it is cut: a word beside it that nobody knows, and a counterbore without its hole.
//! Provenance: original code.

use super::page::{Arc, dist};
use super::places::Round;
use super::prism::Prism;
use super::{Given, Res, stop};

impl Prism<'_> {
    pub fn known_words(&self, given: &Given) -> Res<()> {
        let Some(other) = &given.other else {
            return Ok(());
        };
        let rule = "a word beside a hole that the builder does not know";
        let about = format!("\"{other}\" beside {}", given.name());
        Err(stop(rule, &about))
    }

    /// The wide end of a counterbore has the hole in it.
    pub fn has_inner(&self, view: usize, round: &Round) -> Res<()> {
        let (given, arc) = (&self.solver.sizes[round.given], &round.arc);
        let inner =
            |c: &Arc| c.whole() && c.radius < arc.radius - 0.5 && dist(c.centre, arc.centre) < 1.0;
        if given.wider && !self.solver.views[view].arcs.iter().any(inner) {
            return Err(stop("a counterbore without the hole in it", &given.name()));
        }
        Ok(())
    }
}
