//! Names for the parameters: from the words on the page (plate length: plate_length), else from what the size
//! is on the part (hole_1_diameter), else from the kind and its number (length_1, diameter_2, radius_1).
//! Provenance: original code; which names are allowed follows SolidCraft's guide to parameters
//! (docs/book/src/guide/parameters.md) and what solidcraft-cli 0.68.0 refuses.

use crate::file::Kind;
use std::collections::HashSet;

/// SolidCraft's limit for a whole name, in bytes.
const MAX: usize = 64;
/// Units, functions and constants of SolidCraft's expressions: no parameter can have these names.
const RESERVED: [&str; 56] = [
    "mm", "cm", "m", "km", "um", "nm", "in", "inch", "ft", "yd", "mil", "deg", "rad", "g", "kg",
    "lb", "ml", "sin", "cos", "tan", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh",
    "asinh", "acosh", "atanh", "sqrt", "abs", "sign", "min", "max", "floor", "ceil", "round",
    "trunc", "mod", "exp", "ln", "log", "log10", "pow", "hypot", "if", "lt", "le", "gt", "ge",
    "eq", "ne", "pi", "PI", "µm",
];

fn allowed(c: char) -> bool {
    c.is_ascii_digit() || c.is_alphabetic() || c == '_'
}

fn cut(text: &str, max: usize) -> &str {
    let mut end = text.len().min(max);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// A name from words, or none when nothing of them can stand in one.
fn from_words(words: &str) -> Option<String> {
    let mut name = String::new();
    for c in words.to_lowercase().chars() {
        if c != '_' && allowed(c) {
            name.push(c);
        } else if !name.is_empty() && !name.ends_with('_') {
            name.push('_');
        }
    }
    let name = cut(&name, 50).trim_end_matches('_');
    let first = name.chars().next()?;
    Some(if first.is_ascii_digit() || RESERVED.contains(&name) {
        format!("size_{name}")
    } else {
        name.into()
    })
}

/// The name of a size: `role` is what it is on the part, when that is known; `number` counts the sizes of its
/// kind in the file, from 1.
pub fn propose(words: Option<&str>, role: Option<&str>, kind: Kind, number: usize) -> String {
    let kind = match kind {
        Kind::Length => "length",
        Kind::Diameter => "diameter",
        Kind::Radius => "radius",
        Kind::Angle => "angle",
        Kind::Note => "note",
    };
    words
        .and_then(from_words)
        .or_else(|| role.map(String::from))
        .unwrap_or_else(|| format!("{kind}_{number}"))
}

/// `name`, or with the first free number behind it when another row has it.
pub fn free(name: String, used: &HashSet<String>) -> String {
    if !used.contains(&name) {
        return name;
    }
    (2..)
        .map(|n| format!("{name}_{n}"))
        .find(|n| !used.contains(n))
        .unwrap_or(name)
}

/// Whether a person's name for a parameter is allowed; else what to do.
pub fn check(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("Type a name.".into());
    }
    if name.len() > MAX {
        return Err("The name is too long: at most 64 letters.".into());
    }
    if !name.chars().all(allowed) || name.starts_with(|c: char| c.is_ascii_digit()) {
        return Err(
            "A name has only letters, digits and _ and does not start with a digit, such as plate_length."
                .into(),
        );
    }
    if RESERVED.contains(&name) {
        return Err(format!(
            "SolidCraft uses \"{name}\" for a unit or a function. Choose another name."
        ));
    }
    Ok(())
}
