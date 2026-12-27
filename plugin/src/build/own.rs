//! What the drawing says about how far one size may be off, in the form that SolidCraft takes, and whether SolidCraft
//! saved what was meant.
//! Provenance: original code; what SolidCraft does with it was tried with 0.68.0 and 0.69.1 (tools/roundtrip/test_precision.py).

use crate::file::Tolerance;
use serde_json::{Value, json};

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
    /// The exact size, in a frame: it gets no tolerance, and SolidCraft shows it in a frame.
    Basic,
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

    pub fn json(&self) -> Value {
        match self {
            Own::PlusMinus { plus, minus } => json!({"plus": plus, "minus": minus}),
            Own::Fit(code) => json!({"fit": code}),
            Own::Reference | Own::Basic => Value::Null,
        }
    }

    /// The role of the dimension; none for an ordinary one.
    pub fn role(&self) -> Option<&'static str> {
        match self {
            Own::Reference => Some("auxiliary"),
            Own::Basic => Some("exact"),
            _ => None,
        }
    }
}

/// The code of a fit for a hole, such as H7, when the word is one. Only H: M6 and R5 are other things beside a
/// hole, and h7 is a fit for a shaft. SolidCraft takes the grades 1 to 18, and says so when it refuses another.
pub fn fit(word: &str) -> Option<String> {
    let grade: u32 = word.strip_prefix('H')?.parse().ok()?;
    let right = (1..=18).contains(&grade) && word == format!("H{grade}");
    right.then(|| word.into())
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

#[cfg(test)]
mod tests {
    use super::*;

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
        for word in [
            "h7", "M6", "R5", "H", "H7/g6", "H123", "H99", "H0", "H07", "H+7", "HOLE", "THRU",
        ] {
            assert_eq!(fit(word), None, "{word}");
        }
        assert!(is_saved(&json!({"fit": "H7"}), &json!({"fit": "H7"})));
        assert!(!is_saved(&json!({"fit": "H7"}), &json!({"fit": "H8"})));
    }
}
