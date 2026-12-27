//! Which parameter of the open design belongs to a size of the file. Only the random key of a mark, with
//! the hash and the page of the drawing, proves it. All else is a question to the person.
//! Provenance: original code; the key is docs/format.md of this repository.

use crate::comment;
use crate::design::Parameter;
use crate::kept::{Kept, Size};
use crate::names;

/// What the design has of a size.
pub enum Found<'a> {
    Nothing,
    /// Made from this very mark.
    Ours(&'a Parameter),
    /// Made from a mark with the same id, but without a key: the web page uses an id again.
    Maybe(&'a Parameter),
    /// Made by pdf2sc from something else, which the text names.
    Elsewhere(&'a Parameter, String),
    /// The name is in use for something that is not from pdf2sc. It is never changed.
    Taken(&'a Parameter),
}

impl<'a> Found<'a> {
    pub fn parameter(&self) -> Option<&'a Parameter> {
        match self {
            Found::Nothing => None,
            Found::Ours(p) | Found::Maybe(p) | Found::Elsewhere(p, _) | Found::Taken(p) => Some(p),
        }
    }
}

/// Whether the parameter was made from this page of this drawing.
pub fn is_here(kept: &Kept, p: &Parameter) -> bool {
    p.mark()
        .is_some_and(|m| m.hash == kept.hash && m.page == kept.page)
}

fn has_key(p: &Parameter, size: &Size) -> bool {
    p.mark()
        .is_some_and(|m| m.key().is_some() && m.key() == size.key.as_deref())
}

fn has_id(p: &Parameter, size: &Size) -> bool {
    p.mark().is_some_and(|m| m.id() == Some(size.id.as_str()))
}

/// Where a parameter with a mark comes from, when that is not this mark.
fn origin(kept: &Kept, p: &Parameter) -> String {
    match p.mark() {
        Some(m) if m.hash != kept.hash => "from another drawing".into(),
        Some(m) if m.page != kept.page => format!("from page {} of this drawing", m.page),
        _ => "from another mark on this drawing".into(),
    }
}

pub fn find<'a>(kept: &Kept, size: &Size, design: &'a [Parameter]) -> Found<'a> {
    let named = |p: &Parameter| size.name.as_deref() == Some(p.name.as_str());
    // The person has said that this is a new size: only its own name leads to a parameter then.
    let allowed = |p: &Parameter| !size.own || named(p);
    let ours = |p: &&Parameter| has_key(p, size) && is_here(kept, p);
    if let Some(p) = design.iter().find(ours) {
        return Found::Ours(p);
    }
    if let Some(p) = design.iter().find(|p| has_key(p, size) && allowed(p)) {
        return Found::Elsewhere(p, origin(kept, p));
    }
    let mark = comment::mark(size, kept);
    let like = |p: &&Parameter| (p.mark().is_some_and(|m| m.text == mark), named(p));
    let by_id = design
        .iter()
        .rev()
        .filter(|p| has_id(p, size) && is_here(kept, p) && allowed(p));
    if let Some(p) = by_id.max_by_key(like) {
        return Found::Maybe(p);
    }
    match design.iter().find(|p| named(p)) {
        None => Found::Nothing,
        Some(p) if p.mark().is_some() => Found::Elsewhere(p, origin(kept, p)),
        Some(p) => Found::Taken(p),
    }
}

/// The names of other parameters that carry the mark of `ours` too, such as after a copy of its comment.
pub fn copies(design: &[Parameter], ours: &Parameter) -> Vec<String> {
    let same = |p: &&Parameter| match (p.mark(), ours.mark()) {
        (Some(a), Some(b)) => (a.who, a.hash, a.page) == (b.who, b.hash, b.page),
        _ => false,
    };
    design
        .iter()
        .filter(|p| p.name != ours.name)
        .filter(same)
        .map(|p| p.name.clone())
        .collect()
}

/// Whether the parameter was made from a mark of this page that the file does not have.
pub fn is_gone(kept: &Kept, p: &Parameter) -> bool {
    is_here(kept, p) && !kept.sizes.iter().any(|s| has_key(p, s))
}

/// A parameter of the same kind from this page that the file does not have: a size without a parameter may be it,
/// marked once more. `gone`: those of the design that `is_gone` names.
pub fn lost<'a>(size: &Size, gone: &[&'a Parameter]) -> Option<&'a Parameter> {
    let kind = |p: &&&Parameter| p.mark().is_some_and(|m| m.facts.starts_with(size.called()));
    gone.iter().find(kind).copied()
}

/// Whether a row of another mark must not get the name of this parameter by itself.
pub fn is_reserved(kept: &Kept, p: &Parameter) -> bool {
    p.mark().is_some_and(|m| m.hash == kept.hash) || kept.sizes.iter().any(|s| has_key(p, s))
}

/// The parameter from another mark that has the name which the file gives this size.
pub fn twin<'a>(size: &Size, found: &Found, design: &'a [Parameter]) -> Option<&'a Parameter> {
    let name = names::propose(Some(size.words.as_deref()?), None, size.kind, 0);
    let same = found.parameter().is_some_and(|p| p.name == name);
    if same || size.name.as_deref() == Some(name.as_str()) {
        return None;
    }
    design.iter().find(|p| p.name == name && p.mark().is_some())
}
