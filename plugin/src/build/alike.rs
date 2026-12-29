//! Equal rounds in a file that rounds its places (#106). The radius that follows from a part of a circle is then off by more
//! than the places are, and for each round by another bit. When a count or TYP says how many are equal, they are taken for
//! equal, and that is said. Two radii that can be told apart on the drawing stay two.
//! Provenance: original code.

use super::Given;
use super::given::Sizes;
use super::page::{Arc, P, View, circle, dist, near};
use super::unplaced::{EQUAL, equal, is_round, own};
use crate::file::Kind;
use std::f64::consts::{FRAC_PI_3, PI, TAU};

/// Points: how far the ends of two equal rounds may differ in width.
const ENDS: f64 = 0.3;

/// How far the widest and the narrowest of all equal rounds may differ, as a share of the widest: less than R5 and R5.2. Rounds
/// less than `EQUAL` apart on the paper are one before this is asked.
const SPREAD: f64 = 0.03;

/// Points: the places of two arcs of one circle lie so near to it. With 0.1 an R20 and an R20.4 around one middle would be one.
const ON: f64 = 0.06;
/// A share of the radius: as far the radii of two such arcs are off, not more.
const OFF: f64 = 0.05;

/// The circle that both arcs are a part of, when the ends and the middle of each lie on it (#188). A short arc has a radius and a
/// middle that are off by much more than its places are.
fn one_circle(a: &Arc, b: &Arc) -> Option<(P, f64)> {
    if a.whole() || b.whole() {
        return None;
    }
    let places = |c: &Arc| [c.at(0.0), c.at(c.sweep / 2.0), c.at(c.sweep)];
    let (first, second) = (places(a), places(b));
    let (centre, radius) = circle(&[first[0], first[2], second[1]])?;
    let mut all = first.iter().chain(&second);
    let is_on = all.all(|p| near(dist(*p, centre), radius, ON));
    let fits = [a, b].iter().all(|c| near(c.radius, radius, OFF * radius));
    (is_on && fits).then_some((centre, radius))
}

/// Gives two arcs of one circle its middle and its radius. Returns what is told about that.
fn of_one_circle(view: &mut View) -> Vec<String> {
    let mut told = Vec::new();
    for i in 1..view.arcs.len() {
        for k in 0..i {
            let Some((centre, radius)) = one_circle(&view.arcs[i], &view.arcs[k]) else {
                continue;
            };
            // Those that the file has with one radius need no word.
            if !near(view.arcs[i].radius, view.arcs[k].radius, EQUAL) {
                told.push(format!(
                    "two arcs in {} are taken as one circle",
                    view.called()
                ));
            }
            for n in [i, k] {
                let arc = &mut view.arcs[n];
                let [from, to] = arc
                    .ends()
                    .map(|p| (p[1] - centre[1]).atan2(p[0] - centre[0]));
                *arc = Arc {
                    centre,
                    radius,
                    from,
                    sweep: (to - from).rem_euclid(TAU),
                    ..*arc
                };
            }
        }
    }
    told.dedup();
    told
}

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

fn one_radius(rounds: &[Arc]) -> bool {
    let all = || rounds.iter().map(|a| a.radius);
    let widest = all().fold(0.0, f64::max);
    near(widest, all().fold(widest, f64::min), SPREAD * widest)
}

/// What a size at a round says about its radius.
fn radius(s: &Given) -> f64 {
    let by = if s.kind == Kind::Diameter { 0.5 } else { 1.0 };
    by * s.value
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
pub fn level(views: &mut [View], sizes: &Sizes) -> Vec<String> {
    let mut told: Vec<String> = views.iter_mut().flat_map(of_one_circle).collect();
    for s in &sizes.used {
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
        // One for reference may say the same radius.
        let differs = |o: &Given| !near(radius(o), radius(s), 1e-6);
        let mut aside = sizes.aside.iter().map(|a| &a.0);
        let clear = !sizes.used.iter().any(|o| o.size != s.size && other(o))
            && !aside.any(|o| differs(o) && other(o));
        if !many || !clear || !one_radius(&all) || s.count > 1 && s.count as usize != n {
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

/// Whether a size at `own`, which counts for so many, can be the one of this equal round too. When there are exactly so many of
/// its own kind, whole circles or arcs, it is for them only: a hole says nothing about a corner of the same radius (#201).
pub fn can_be_for(view: &View, own: &Arc, count: u32, other: &Arc) -> bool {
    let one_kind = own.whole() == other.whole() || dist(own.centre, other.centre) < 0.3;
    near(own.radius, other.radius, EQUAL)
        && (one_kind || equal(view, own, |_| true).len() != count as usize)
}

/// Whether the equal rounds of a view are drawn in more than one width of line. That speaks against one size for all of them: one
/// can be only a mark (#201).
pub fn in_two_widths(view: &View, like: &Arc) -> bool {
    let equal = |a: &&Arc| a.whole() == like.whole() && near(a.radius, like.radius, EQUAL);
    let mut all = view.arcs.iter().filter(equal);
    all.any(|a| a.other != like.other)
}

pub fn by_typ(name: &str, n: usize) -> String {
    format!("{name} counts for {n} equal rounds of its view, because TYP stands beside it")
}

/// TYP at a round: it counts for all equal ones of its view that have no size of their own. Not when
/// they are drawn in two widths of line: it is a size at one of several then, and that is a question.
pub fn typical(views: &[View], sizes: &mut [Given], told: &mut Vec<String>) {
    for i in 0..sizes.len() {
        let s = &sizes[i];
        if !s.typical || s.count > 1 || !is_round(s) {
            continue;
        }
        let Some((view, arc)) = views.iter().find_map(|v| Some((v, own(v, s)?))) else {
            continue;
        };
        if in_two_widths(view, arc) {
            continue;
        }
        let others: Vec<usize> = (0..sizes.len())
            .filter(|k| *k != i && is_round(&sizes[*k]))
            .filter_map(|k| Some(own(view, &sizes[k])?.id))
            .collect();
        let n = equal(view, arc, |a| !others.contains(&a.id)).len();
        if n > 1 {
            told.push(by_typ(&sizes[i].name(), n));
            sizes[i].count = n as u32;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The upper arc over a chord of 60 points, `high` points high at its middle.
    fn over(high: f64) -> Arc {
        let radius = (900.0 + high * high) / (2.0 * high);
        let sweep = 2.0 * (30.0 / radius).asin();
        Arc {
            centre: [0.0, radius - high],
            radius,
            from: 1.5 * PI - sweep / 2.0,
            sweep,
            id: 0,
            other: None,
        }
    }

    #[test]
    fn flat_arcs_with_quite_other_radii_are_not_one_circle() {
        assert!(one_circle(&over(8.0), &over(8.05)).is_some());
        // As near to each other on the paper, but one radius is 900 points and the other 818.
        assert!(one_circle(&over(0.5), &over(0.55)).is_none());
    }

    #[test]
    fn two_radii_around_one_middle_are_two_rounds() {
        // 3 points for a mm: R20 above, and below R20 or R20.4.
        let arc = |radius: f64, toward: f64| Arc {
            centre: [0.0, 0.0],
            radius,
            from: toward * PI - 0.5,
            sweep: 1.0,
            id: 0,
            other: None,
        };
        assert!(one_circle(&arc(60.0, 1.5), &arc(60.0, 0.5)).is_some());
        assert!(one_circle(&arc(60.0, 1.5), &arc(61.2, 0.5)).is_none());
    }
}
