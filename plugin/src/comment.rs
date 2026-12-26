//! What the plugin writes into a parameter's comment: which dimension of which drawing it is, its text,
//! its tolerance and what was doubtful. By this mark a second run finds the parameter again, also when
//! the person has renamed it. What a person writes before or behind the mark stays.
//! Provenance: original code.

use crate::file::Tolerance;
use crate::kept::Size;
use crate::short;

const START: &str = "[pdf2sc ";
/// How much of the drawing's hash stands in the mark.
pub const HASH: usize = 12;

pub struct Mark<'a> {
    pub id: &'a str,
    pub hash: &'a str,
    /// The whole mark, from its [ to its ].
    pub text: &'a str,
}

/// The first mark in a comment.
pub fn find(comment: &str) -> Option<Mark<'_>> {
    let start = comment.find(START)?;
    let end = start + comment[start..].find(']')?;
    let (head, _) = comment[start + START.len()..end].split_once(':')?;
    let (id, hash) = head.split_once(' ')?;
    (hash.len() == HASH).then_some(Mark {
        id,
        hash,
        text: &comment[start..=end],
    })
}

/// `comment` with `mark` in the place of the old one, or alone.
pub fn put(comment: &str, mark: &str) -> String {
    match find(comment) {
        Some(old) => comment.replacen(old.text, mark, 1),
        None if comment.trim().is_empty() => mark.into(),
        None => format!("{} {mark}", comment.trim_end()),
    }
}

/// `±0.1`, `+0.2 -0.1`: the two differences, in the unit of the size.
pub fn tolerance(t: Tolerance) -> String {
    if t.upper == -t.lower {
        return format!("±{}", t.upper.abs());
    }
    let sign = |n: f64| {
        if n > 0.0 {
            format!("+{n}")
        } else {
            format!("{n}")
        }
    };
    format!("{} {}", sign(t.upper), sign(t.lower))
}

/// The mark of a size.
pub fn mark(size: &Size, hash: &str, drawing: &str) -> String {
    let mut facts = vec![format!(
        "on the drawing \"{}\"",
        short(size.text.as_deref().unwrap_or(""), 40)
    )];
    if let Some(t) = size.tolerance {
        let unit = size.unit.map_or("", |u| u.sign());
        facts.push(format!("tolerance {} {unit}", tolerance(t)));
    }
    if size.count > 1 {
        facts.push(format!("{} times", size.count));
    }
    if let Some(first) = &size.first {
        facts.push(format!("corrected, first read as \"{first}\""));
    }
    if size.doubtful {
        facts.push("marked as doubtful".into());
    }
    if !drawing.is_empty() {
        facts.push(format!("from {drawing}"));
    }
    let facts = facts.join(", ").replace('[', "(").replace(']', ")");
    format!("{START}{} {hash}: {facts}]", size.id)
}
