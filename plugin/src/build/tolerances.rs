//! Tolerances for SolidCraft: which dimension of a sketch can carry the tolerance of a size, and the calls for it.
//! A place that is a formula has no dimension. So one corner or middle for each such size is held by two dimensions
//! instead, whose values are the same formulas. The part stays the same, and follows its parameters as before.
//! Provenance: original code; what SolidCraft does with it was tried with 0.68.0 and 0.69.1 (tools/roundtrip/test_precision.py).

use super::corners::{Side, Spot};
use super::num::Num;
use super::own::Own;
use super::steps::Step;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

pub const TOLERANCE: &str = "sketch.dimension_tolerance";
/// In the arguments of a step: the dimension that was made last, and a curve of the sketch by its number.
pub const DIMENSION: &str = "@dimension";
pub const CURVE: &str = "@curve ";

/// A size with a tolerance.
#[derive(Clone)]
pub struct Owned {
    /// How long it is, in mm.
    pub long: f64,
    pub own: Own,
    /// It is the general tolerance of the drawing.
    pub general: bool,
}

/// By the number of the size.
pub type Owns = BTreeMap<usize, Owned>;

/// A corner or the middle of a circle, by the number of the side that ends there.
type Place = usize;

/// How one of the two directions of a free place is held.
struct Hold {
    /// None: from the origin of the sketch.
    from: Option<Place>,
    by: Num,
    size: Option<usize>,
}

/// The places of one sketch that are held by dimensions and not by formulas.
#[derive(Default)]
pub struct Held {
    free: BTreeMap<Place, [Hold; 2]>,
}

/// Where a side ends, or the middle of a circle.
fn end(side: &Side) -> &Spot {
    match side {
        Side::Line(_, q) => q,
        Side::Arc(_, _, q, _) => q,
        Side::Circle(centre, _) => centre,
    }
}

/// Whether the place can stand by itself: the middle of a circle, or the end of a line at which the next one goes on.
fn can_be_free(sides: &[Side], i: Place) -> bool {
    match (&sides[i], sides.get(i + 1)) {
        (Side::Circle(..), _) => true,
        (Side::Line(_, q), Some(Side::Line(p, _))) => p == q,
        _ => false,
    }
}

/// A distance that a dimension can have. Its value is above 0, and it goes by a size.
fn is_long(n: &Num) -> bool {
    n.value.abs() > 1e-6 && !n.is_plain()
}

impl Held {
    /// Finds for each length in `owns` that is not in `done` two places of the sketch that are so far apart. Those with
    /// a tolerance of their own choose first.
    pub fn new(sides: &[Side], owns: &Owns, done: &BTreeSet<usize>) -> Self {
        let mut out = Held::default();
        let mut anchors: BTreeSet<Place> = BTreeSet::new();
        for general in [false, true] {
            let open = |s: &usize, o: &Owned| o.general == general && !done.contains(s);
            for (size, owned) in owns.iter().filter(|(s, o)| open(s, o)) {
                out.hold(sides, (*size, owned.long), &mut anchors);
            }
        }
        out
    }

    fn hold(&mut self, sides: &[Side], size: (usize, f64), anchors: &mut BTreeSet<Place>) -> bool {
        let places = 0..sides.len();
        let from = std::iter::once(None).chain(places.clone().map(Some));
        for from in from {
            for to in places.clone() {
                if from == Some(to) || !can_be_free(sides, to) || anchors.contains(&to) {
                    continue;
                }
                if from.is_some_and(|a| self.free.contains_key(&a)) {
                    continue;
                }
                for way in 0..2 {
                    if self.try_at(sides, size, from, to, way) {
                        anchors.extend(from);
                        return true;
                    }
                }
            }
        }
        false
    }

    fn try_at(
        &mut self,
        sides: &[Side],
        (size, long): (usize, f64),
        from: Option<Place>,
        to: Place,
        way: usize,
    ) -> bool {
        let at = end(&sides[to]);
        // The numbers first: there can be very many pairs of places.
        let start = from.map_or(0.0, |a| end(&sides[a])[way].value);
        if ((at[way].value - start).abs() - long).abs() > 1e-6 {
            return false;
        }
        let by = match from {
            None => at[way].clone(),
            Some(a) => at[way].sub(&end(&sides[a])[way]),
        };
        if by.only() != Some(size) || !is_long(&by) {
            return false;
        }
        let size = Some(size);
        let hold = Hold { from, by, size };
        if let Some(both) = self.free.get_mut(&to) {
            let open = both[way].size.is_none();
            if open {
                both[way] = hold;
            }
            return open;
        }
        let across = at[1 - way].clone();
        if !is_long(&across) {
            return false;
        }
        let other = Hold {
            from: None,
            by: across,
            size: None,
        };
        let both = if way == 0 {
            [hold, other]
        } else {
            [other, hold]
        };
        self.free.insert(to, both);
        true
    }

    /// The place as plain numbers, when it is one that dimensions hold.
    pub fn point(&self, i: Place, at: &Spot) -> Option<Value> {
        self.free
            .contains_key(&i)
            .then(|| json!([at[0].value, at[1].value]))
    }

    /// The dimensions that hold the free places, each with its tolerance behind it, and the sizes that got one.
    pub fn steps(&self, sides: &[Side], owns: &Owns) -> (Vec<Step>, Vec<usize>) {
        let name = |i: Place| match &sides[i] {
            Side::Circle(..) => format!("{CURVE}{i}.center"),
            _ => format!("{CURVE}{i}.end"),
        };
        let (mut steps, mut sizes) = (Vec::new(), Vec::new());
        for (place, both) in &self.free {
            for (hold, way) in both.iter().zip(["horizontal", "vertical"]) {
                let from = hold.from.map_or("origin".into(), name);
                // A dimension has no sign: the place stays on the side where it is drawn.
                let by = hold.by.times(hold.by.value.signum());
                let args =
                    json!({"entities": [from, name(*place)], "type": way, "value": by.text()});
                steps.push(("sketch.dimension".into(), args));
                if let Some((size, own)) = hold.size.and_then(|s| Some((s, &owns.get(&s)?.own))) {
                    steps.push(tolerance(size, own));
                    sizes.push(size);
                }
            }
        }
        (steps, sizes)
    }
}

/// The step that gives the last dimension the tolerance of this size.
pub fn tolerance(size: usize, own: &Own) -> Step {
    let mut args = json!({"dimension": DIMENSION, "tolerance": own.json(), "size": size});
    if let Some(role) = own.role() {
        args["role"] = json!(role);
    }
    (TOLERANCE.into(), args)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(all: &[Spot]) -> Vec<Side> {
        let next = |i: usize| all[(i + 1) % all.len()].clone();
        (0..all.len())
            .map(|i| Side::Line(all[i].clone(), next(i)))
            .collect()
    }

    /// How long the sizes of these tests are.
    const LONG: [f64; 4] = [20.0, 15.0, 30.0, 10.0];

    fn owned(long: f64, own: &Own, general: bool) -> Owned {
        let own = own.clone();
        Owned { long, own, general }
    }

    fn owns(sizes: &[usize]) -> Owns {
        let own = Own::PlusMinus {
            plus: 0.1,
            minus: 0.05,
        };
        let long = |s: usize| LONG.get(s).copied().unwrap_or(1.0);
        sizes
            .iter()
            .map(|s| (*s, owned(long(*s), &own, false)))
            .collect()
    }

    fn dimensions(sides: &[Side], sizes: &[usize]) -> (Vec<String>, Vec<usize>) {
        let owns = owns(sizes);
        let held = Held::new(sides, &owns, &BTreeSet::new());
        let (steps, got) = held.steps(sides, &owns);
        let texts = steps.iter().filter(|s| s.0 == "sketch.dimension");
        let text = |a: &Value| format!("{} {} {}", a["entities"], a["type"], a["value"]);
        (texts.map(|s| text(&s.1)).collect(), got)
    }

    #[test]
    fn one_corner_carries_both_sizes_of_a_plate() {
        let (w, h, zero) = (Num::size(0, 20.0), Num::size(1, 15.0), Num::zero());
        let sides = lines(&[
            [zero.clone(), zero.clone()],
            [w.clone(), zero.clone()],
            [w.clone(), h.clone()],
            [zero.clone(), h],
        ]);
        let (steps, sizes) = dimensions(&sides, &[0, 1]);
        assert_eq!(sizes, [0, 1]);
        assert_eq!(
            steps,
            [
                r#"["origin","@curve 1.end"] "horizontal" "{0}""#,
                r#"["origin","@curve 1.end"] "vertical" "{1}""#
            ]
        );
        let held = Held::new(&sides, &owns(&[0]), &BTreeSet::new());
        assert_eq!(held.point(1, end(&sides[1])), Some(json!([20.0, 15.0])));
        assert_eq!(held.point(0, end(&sides[0])), None);
        assert_eq!(dimensions(&sides, &[]).0.len(), 0, "nothing is changed");
    }

    #[test]
    fn a_size_from_step_to_step_hangs_on_a_corner_that_stays() {
        let (a, b, h, k) = (
            Num::size(0, 20.0),
            Num::size(1, 15.0),
            Num::size(2, 30.0),
            Num::size(3, 10.0),
        );
        let (both, zero) = (a.add(&b), Num::zero());
        let sides = lines(&[
            [zero.clone(), zero.clone()],
            [both.clone(), zero.clone()],
            [both, k.clone()],
            [a.clone(), k],
            [a, h.clone()],
            [zero, h],
        ]);
        let (steps, sizes) = dimensions(&sides, &[1]);
        assert_eq!(sizes, [1]);
        assert_eq!(
            steps,
            [
                r#"["@curve 0.end","@curve 2.end"] "horizontal" "{1}""#,
                r#"["origin","@curve 2.end"] "vertical" "{3}""#
            ]
        );
        // Each of several: none is held from a place that is free itself.
        let (steps, mut sizes) = dimensions(&sides, &[0, 1, 2, 3]);
        sizes.sort_unstable();
        assert!(sizes.contains(&0) && sizes.contains(&2), "{steps:?}");
        for step in &steps {
            let from = step.split('"').nth(1).unwrap_or_default();
            let free = |s: &String| s.contains(&format!(",\"{from}\"]"));
            assert!(from == "origin" || !steps.iter().any(free), "{steps:?}");
        }
    }

    #[test]
    fn a_middle_below_the_origin_is_held_without_a_sign() {
        let centre = [Num::size(0, 20.0), Num::size(1, 15.0).times(-1.0)];
        let sides = [Side::Circle(centre, Num::size(2, 9.0).times(0.5))];
        let (steps, sizes) = dimensions(&sides, &[1]);
        assert_eq!(sizes, [1]);
        assert_eq!(steps[1], r#"["origin","@curve 0.center"] "vertical" "{1}""#);
        // A size that is no distance in the sketch, such as a depth, gets none.
        assert_eq!(dimensions(&sides, &[7]).1.len(), 0);
    }
}
