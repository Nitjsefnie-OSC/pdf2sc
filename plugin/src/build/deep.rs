//! How deep a hole is, as a note about it says: `x 9 DEEP`, `↧ 9`, `DEPTH 9 mm`.
//! Provenance: original code.

use crate::file::{Dimension, Unit};

/// What a note about a depth says.
#[derive(Debug, PartialEq)]
pub struct Said {
    /// The number, with its unit when the note names one.
    pub text: String,
    pub value: f64,
    /// It is in another unit than the drawing: nobody but the person can say how deep the hole is.
    pub other_unit: bool,
}

/// `x 9 DEEP`, `↧ 9`, `DEPTH 9 mm`, in a drawing with this unit. None when the note says more than one number or another
/// word, or when its number can mean two: then nobody knows what is meant.
pub fn deep(text: &str, unit: Unit) -> Option<Said> {
    let text = text
        .to_uppercase()
        .replace('↧', " DEEP ")
        .replace(['\u{201d}', '\u{2033}'], "\"");
    let (mut number, mut its) = (None, None);
    for word in text.split_whitespace() {
        let bare = word.trim_end_matches(['.', ',', ';']);
        if matches!(bare, "" | "X" | "×" | "DEEP" | "DP" | "DEPTH") {
            continue;
        }
        let digits = bare.trim_end_matches(|c: char| c.is_alphabetic() || c == '"');
        if !digits.is_empty() && number.replace(digits.to_string()).is_some() {
            return None;
        }
        let named = &bare[digits.len()..];
        if !named.is_empty() && its.replace(crate::number::unit_of(named)?.ok()?).is_some() {
            return None;
        }
    }
    let number = number?;
    let value = crate::number::decimal_of(&number).filter(|v| *v >= crate::number::LEAST)?;
    Some(Said {
        text: its.map_or(number.clone(), |u| format!("{number} {}", u.sign())),
        value,
        other_unit: its.is_some_and(|u| u != unit),
    })
}

/// The depth that a note gives a hole.
pub fn depth_of(d: &Dimension, unit: Unit) -> Option<Said> {
    d.belongs_to.as_ref()?;
    deep(d.text.as_deref()?, unit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_depth_is_one_plain_number_and_nothing_else() {
        for (text, number) in [
            ("x 9 DEEP", Some("9")),
            ("↧ 12.5", Some("12.5")),
            ("DEPTH 9 mm", Some("9 mm")),
            ("X .50 DP.", Some(".50")),
            ("9 MIN DEEP", None),
            ("9 DEEP 12 DRILL", None),
            ("DEEP", None),
            ("1/2 DEEP", None),
        ] {
            let said = deep(text, Unit::Mm).map(|s| s.text);
            assert_eq!(said.as_deref(), number, "{text}");
        }
    }
}
