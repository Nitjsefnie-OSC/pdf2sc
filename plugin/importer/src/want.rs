//! What a person wants from a drawing, as the form of SolidCraft hands it over.
//! Provenance: original code; moved out of lib.rs.

use crate::tried::Answers;
use pdf2sc_reader::sizes::Unit;
use serde_json::Value;

/// What the person wants from a drawing: the fields of the form that SolidCraft shows before it opens one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Want {
    pub then: Then,
    /// None: from the drawing.
    pub unit: Option<Unit>,
    pub answers: Answers,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Then {
    #[default]
    Model,
    /// The sizes first, and no part.
    Review,
}

/// The words of plugin.json for them.
const REVIEW: &str = "Review first";
const INCHES: &str = "Inches";
const MILLIMETERS: &str = "Millimeters";

impl Want {
    /// `options`: what SolidCraft hands over, by the schema in plugin.json.
    pub fn new(options: &str) -> Self {
        let options: Value = serde_json::from_str(options).unwrap_or_default();
        let word = |name: &str| options.get(name).and_then(Value::as_str);
        Self {
            then: match word("then") {
                Some(REVIEW) => Then::Review,
                _ => Then::Model,
            },
            unit: match word("unit") {
                Some(INCHES) => Some(Unit::Inch),
                Some(MILLIMETERS) => Some(Unit::Mm),
                _ => None,
            },
            answers: Answers::new(&options),
        }
    }
}
