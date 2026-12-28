//! What a length on the page is on the part, by the scale of the drawing.
//! Provenance: original code.

use super::page::dist;
use crate::file::{Drawing, Unit};
use crate::measure::tidy;

/// What the page measures as so many mm of the part, for one point of the page.
pub fn scale(drawing: &Drawing) -> Option<f64> {
    let (scale, unit) = (drawing.scale.as_ref()?, drawing.unit?);
    let long = dist(scale.from, scale.to);
    (long > 0.0).then(|| scale.distance * unit.factor() / long)
}

/// `<12.5>` in a text becomes what it is on the part.
pub fn on_part(text: &str, drawing: &Drawing) -> String {
    let mut out = String::new();
    for (i, part) in text.split('<').enumerate() {
        let number = part
            .split_once('>')
            .and_then(|(n, rest)| Some((n.parse::<f64>().ok()?, rest)));
        out += &match (i, number, scale(drawing)) {
            (0, ..) | (_, None, _) => part.to_string(),
            (_, Some((n, rest)), Some(by)) if drawing.unit == Some(Unit::Inch) => {
                format!("about {} in{rest}", tidy(n * by / Unit::Inch.factor(), 2))
            }
            (_, Some((n, rest)), Some(by)) => format!("about {} mm{rest}", tidy(n * by, 1)),
            (_, Some((n, rest)), None) => format!("{} points of the page{rest}", tidy(n, 0)),
        };
    }
    out
}
