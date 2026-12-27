//! The parameters that the open design has.
//! Provenance: original code; the replies are those of SolidCraft's `parameters.list` (v0.68.0).

use crate::comment::{self, Mark, Noted};
use serde_json::Value;

/// `parameters.list` is asked for each source: one reply for all could pass SolidCraft's limit of 1 MiB.
pub const SOURCES: [&str; 4] = ["user", "sketch", "driven", "feature"];

#[derive(Clone)]
pub struct Parameter {
    pub name: String,
    pub expression: String,
    /// In mm or degrees; none when SolidCraft cannot work it out.
    pub value: Option<f64>,
    pub unit: String,
    comment: String,
    /// Where in the comment stands what pdf2sc wrote: read once, because the table asks for it very often.
    noted: Option<Noted>,
}

impl Parameter {
    /// `user`: it is the person's own, not one that belongs to a sketch or a feature.
    pub fn new(
        name: &str,
        expression: &str,
        value: Option<f64>,
        unit: &str,
        comment: &str,
        user: bool,
    ) -> Self {
        Parameter {
            name: name.into(),
            expression: expression.into(),
            value,
            unit: unit.into(),
            comment: comment.into(),
            noted: user.then(|| comment::locate(comment)).flatten(),
        }
    }

    pub fn comment(&self) -> &str {
        &self.comment
    }

    pub fn is_angle(&self) -> bool {
        matches!(self.unit.as_str(), "deg" | "°" | "rad")
    }

    pub fn is_length(&self) -> bool {
        let lengths = [
            "mm", "cm", "m", "km", "um", "µm", "nm", "in", "ft", "yd", "mil",
        ];
        lengths.contains(&self.unit.as_str())
    }

    /// What pdf2sc wrote into its comment.
    pub fn mark(&self) -> Option<Mark<'_>> {
        self.noted.as_ref().map(|n| n.read(&self.comment))
    }
}

/// The parameters of the replies to `parameters.list`.
pub fn parameters(replies: &[Value]) -> Vec<Parameter> {
    let text = |p: &Value, key: &str| p.get(key).and_then(Value::as_str).unwrap_or("").to_string();
    replies
        .iter()
        .filter_map(|r| r.get("parameters").and_then(Value::as_array))
        .flatten()
        .map(|p| {
            let user = p.get("source").and_then(Value::as_str) == Some("user");
            let value = p.get("value").and_then(Value::as_f64);
            let [name, expression, unit, comment] =
                ["name", "expression", "unit", "comment"].map(|key| text(p, key));
            Parameter::new(&name, &expression, value, &unit, &comment, user)
        })
        .collect()
}
