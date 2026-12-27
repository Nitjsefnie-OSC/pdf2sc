//! Tolerances for SolidCraft: which dimension of a sketch can carry the tolerance of a size, and the calls for it.
//! A place that is a formula has no dimension. So one corner or middle for each such size is held by two dimensions
//! instead, whose values are the same formulas. The part stays the same, and follows its parameters as before.
//! Provenance: original code; what SolidCraft does with it was tried with 0.68.0 and 0.69.1 (tools/roundtrip/test_precision.py).

use super::corners::{Side, Spot};
use super::num::Num;
use super::steps::Step;
use crate::file::Tolerance;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

pub const TOLERANCE: &str = "sketch.dimension_tolerance";
/// In the arguments of a step: the dimension that was made last, and a curve of the sketch by its number.
pub const DIMENSION: &str = "@dimension";
pub const CURVE: &str = "@curve ";

/// What the drawing says about how far a size may be off, as SolidCraft takes it, but always in mm.
#[derive(Clone, Debug, PartialEq)]
pub enum Own {
    PlusMinus {
        plus: f64,
        minus: f64,
    },
    Fit(String),
    /// Only for reference: it gets no tolerance, and SolidCraft shows it in parentheses.
    Reference,
}

impl Own {
    /// `factor`: how many mm the unit of the size is. None when the two limits are the same: SolidCraft takes no
    /// such tolerance.
    pub fn new(t: Tolerance, factor: f64) -> Option<Own> {
        let own = Own::PlusMinus {
            plus: t.upper * factor,
            minus: 0.0 - t.lower * factor,
        };
        (t.upper > t.lower).then_some(own)
    }

    fn json(&self) -> Value {
        match self {
            Own::PlusMinus { plus, minus } => json!({"plus": plus, "minus": minus}),
            Own::Fit(code) => json!({"fit": code}),
            Own::Reference => Value::Null,
        }
    }
}

/// The code of a fit for a hole, such as H7, when the word is one. Only H: M6 and R5 are other things beside a
/// hole, and h7 is a fit for a shaft.
pub fn fit(word: &str) -> Option<String> {
    let grade = word.strip_prefix('H')?;
    let digits = grade.chars().all(|c| c.is_ascii_digit());
    (digits && (1..=2).contains(&grade.len())).then(|| word.into())
}

/// What `sketch.dimension_tolerance` has to be asked, when one unit of the design is `per` mm: it takes plain
/// numbers in the unit of the design, which can be another one than that of the drawing.
pub fn asked(tolerance: &Value, per: f64) -> Value {
    let number = |key: &str| tolerance.get(key).and_then(Value::as_f64);
    match (number("plus"), number("minus")) {
        (Some(plus), Some(minus)) => json!({"plus": plus / per, "minus": minus / per}),
        _ => tolerance.clone(),
    }
}

/// Whether SolidCraft saved the tolerance that was meant. It replies in mm.
pub fn is_saved(meant: &Value, saved: &Value) -> bool {
    if meant.is_null() || meant.get("fit").is_some() {
        return meant == saved;
    }
    ["plus", "minus"].iter().all(|key| {
        let n = |v: &Value| v.get(*key).and_then(Value::as_f64);
        matches!((n(meant), n(saved)), (Some(a), Some(b)) if (a - b).abs() <= 1e-9 * a.abs().max(1e-3))
    })
}

/// How many mm the unit of the design is, from what came of a tolerance that was sent as if it were 1.
pub fn unit_of(meant: &Value, saved: &Value) -> Option<f64> {
    let widest = |v: &Value| {
        let n = |key: &str| v.get(key).and_then(Value::as_f64);
        Some(n("plus")? + n("minus")?)
    };
    let per = widest(saved)? / widest(meant)?;
    (per.is_finite() && per > 0.0).then_some(per)
}

/// By the number of the size: how long it is in mm, and its tolerance.
pub type Owns = BTreeMap<usize, (f64, Own)>;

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
    /// Finds for each length in `owns` that is not in `done` two places of the sketch that are so far apart.
    pub fn new(sides: &[Side], owns: &Owns, done: &BTreeSet<usize>) -> Self {
        let mut out = Held::default();
        let mut anchors: BTreeSet<Place> = BTreeSet::new();
        for (size, (long, _)) in owns.iter().filter(|(s, _)| !done.contains(s)) {
            out.hold(sides, (*size, *long), &mut anchors);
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
                if let Some((size, own)) = hold.size.and_then(|s| Some((s, &owns.get(&s)?.1))) {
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
    if *own == Own::Reference {
        args["role"] = json!("auxiliary");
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

    fn owns(sizes: &[usize]) -> Owns {
        let own = Own::PlusMinus {
            plus: 0.1,
            minus: 0.05,
        };
        let long = |s: usize| LONG.get(s).copied().unwrap_or(1.0);
        sizes
            .iter()
            .map(|s| (*s, (long(*s), own.clone())))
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

    #[test]
    fn a_tolerance_is_sent_in_the_unit_of_the_design_and_checked() {
        let t = |upper, lower| Tolerance { upper, lower };
        let own = Own::new(t(0.005, -0.002), 25.4).unwrap().json();
        assert_eq!(asked(&own, 1.0), own);
        let inches = asked(&own, 25.4);
        assert!((inches["plus"].as_f64().unwrap() - 0.005).abs() < 1e-15);
        assert!(is_saved(&own, &json!({"plus": 0.127, "minus": 0.0508})));
        // A design in inches takes 0.127 for inches: seen, and the unit is known then.
        let wrong = json!({"plus": 0.127 * 25.4, "minus": 0.0508 * 25.4});
        assert!(!is_saved(&own, &wrong));
        assert!((unit_of(&own, &wrong).unwrap() - 25.4).abs() < 1e-9);
        assert!(!is_saved(&own, &Value::Null) && unit_of(&own, &Value::Null).is_none());
        // Both limits above the size, and one at it.
        let above = Own::new(t(0.2, 0.1), 1.0).unwrap().json();
        assert_eq!(above, json!({"plus": 0.2, "minus": -0.1}));
        let one = Own::new(t(0.0, -0.003), 1.0).unwrap().json();
        assert!(is_saved(&one, &json!({"plus": 0.0, "minus": 0.003})));
        assert_eq!(Own::new(t(0.0, 0.0), 1.0), None);
    }

    #[test]
    fn only_a_fit_for_a_hole_is_one() {
        assert_eq!(fit("H7"), Some("H7".into()));
        assert_eq!(fit("H11"), Some("H11".into()));
        for word in ["h7", "M6", "R5", "H", "H7/g6", "H123", "HOLE", "THRU"] {
            assert_eq!(fit(word), None, "{word}");
        }
        assert!(is_saved(&json!({"fit": "H7"}), &json!({"fit": "H7"})));
        assert!(!is_saved(&json!({"fit": "H7"}), &json!({"fit": "H8"})));
    }
}
