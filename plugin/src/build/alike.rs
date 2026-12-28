//! Equal rounds in a file that rounds its places (#106). The radius that follows from a part of a circle is then off by more
//! than the places are, and for each round by another bit. When a count or TYP says how many are equal, they are taken for
//! equal, and that is said. Two radii that can be told apart on the drawing stay two.
//! Provenance: original code.

use super::Given;
use super::page::{Arc, P, View, dist, near};
use super::unplaced::{equal, is_round, own};
use crate::file::Kind;
use std::f64::consts::{FRAC_PI_3, PI};

/// Points: how far the ends of two equal rounds may differ in width.
const ENDS: f64 = 0.3;

/// The less of its circle a round shows, the more its radius is off for the same slip of its ends. A whole circle has a good
/// radius in any file.
fn alike(a: &Arc, b: &Arc) -> bool {
    let sweep = a.sweep.min(b.sweep).clamp(FRAC_PI_3, PI);
    let by = ENDS / (2.0 * (sweep / 2.0).sin());
    !a.whole() && !b.whole() && near(a.radius, b.radius, by)
}

/// The rounds that are like this one, or like one of those.
fn group(view: &View, first: &Arc) -> Vec<Arc> {
    let mut out = vec![*first];
    let mut i = 0;
    while i < out.len() {
        let more = view.arcs.iter().filter(|a| alike(a, &out[i]));
        let more: Vec<Arc> = more
            .filter(|a| out.iter().all(|o| o.id != a.id))
            .copied()
            .collect();
        out.extend(more);
        i += 1;
    }
    out
}

fn middles(rounds: &[Arc]) -> usize {
    let mut out: Vec<P> = Vec::new();
    for a in rounds {
        if out.iter().all(|p| dist(*p, a.centre) > 0.3) {
            out.push(a.centre);
        }
    }
    out.len()
}

/// Gives the rounds that a size counts for the radius of the one that it stands at. Returns what is told about that.
pub fn level(views: &mut [View], sizes: &[Given]) -> Vec<String> {
    let mut told = Vec::new();
    for s in sizes {
        if !is_round(s) || !(s.typical || s.count > 1) {
            continue;
        }
        let mut at = views.iter().enumerate();
        let Some((i, first)) = at.find_map(|(i, v)| Some((i, *own(v, s)?))) else {
            continue;
        };
        let view = &mut views[i];
        let all = group(view, &first);
        let n = middles(&all);
        let many = n > equal(view, &first, |_| true).len();
        // Another radius that one of them can have: what is equal is not clear then.
        let other = |o: &Given| {
            let its = own(view, o).is_some_and(|arc| all.iter().any(|a| a.id == arc.id));
            its || o.points.is_empty() && o.kind == Kind::Radius
        };
        let clear = !sizes.iter().any(|o| o.size != s.size && other(o));
        if !many || !clear || s.count > 1 && s.count as usize != n {
            continue;
        }
        for arc in &mut view.arcs {
            if all.iter().any(|a| a.id == arc.id) {
                arc.radius = first.radius;
            }
        }
        told.push(format!(
            "{} holds for {n} rounds that the file draws almost alike, as one does that rounds its places",
            s.name()
        ));
    }
    told
}
