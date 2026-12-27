//! What stands beside a size that the drawing has for reference only. No place goes by it, but a word or a count that the
//! drawing contradicts is a question there too, and what is not looked at is named (#78, #91, #92).
//! Provenance: original code.

use super::follows::{COUNT, Long, alike, even, long};
use super::outer::outer_loop;
use super::page::View;
use super::places::Solver;
use super::{Given, Res, stop};
use crate::short;

/// A count of a length at places that the view shows has to be right. True when it was looked at.
fn counted(views: &[View], s: &Given, l: &Long) -> Res<bool> {
    let v = &views[l.view];
    let equal = outer_loop(v).ok().and_then(|of| alike(v, &of, l.k, l.ends));
    let Some(n) = equal.map(|all| all.len()) else {
        return Ok(false);
    };
    if n == s.count as usize {
        return Ok(true);
    }
    let about = format!("{}: {} times, and {n} in {}", s.name(), s.count, v.called());
    Err(stop(COUNT, &about))
}

/// That these are for reference only, in one line, or None when there are none.
pub fn for_reference(sizes: &[&Given]) -> Option<String> {
    let all: Vec<String> = sizes.iter().map(|s| s.name()).collect();
    let what = "which the drawing has for reference only";
    (!all.is_empty()).then(|| format!("{}, {what}", all.join(", ")))
}

/// What stands beside one of them. `looked`: its count was compared with the drawing.
pub fn said_of(s: &Given, looked: bool) -> Vec<String> {
    let mut out = Vec::new();
    if s.count > 1 && !looked {
        out.push(format!(
            "that {} is there {} times: it is for reference only, and nothing checks how many there are",
            s.name(),
            s.count
        ));
    }
    for words in s.centered.iter().chain(&s.other) {
        out.push(format!("\"{}\" beside {}", short(words, 60), s.name()));
    }
    if s.through {
        out.push(format!("\"THRU\" beside {}", s.name()));
    }
    if s.depth.is_some() {
        out.push(format!("a depth of {}", s.name()));
    }
    out
}

/// `sizes`: those that were set aside, and whether they could be used; one that nobody has confirmed is only named. Comes
/// back with what the panel says about them. `turned`: on a turned part no count is looked at.
pub fn said_aside(views: &[View], sizes: &[(Given, bool)], turned: bool) -> Res<Vec<String>> {
    let all: Vec<&Given> = sizes.iter().map(|s| &s.0).collect();
    let Some(first) = for_reference(&all) else {
        return Ok(Vec::new());
    };
    let solver = Solver::new(views, &[])?;
    let mut out = vec![first];
    for (s, usable) in sizes {
        let place = long(&solver, s).filter(|_| *usable);
        if let (Some(_), Some(l)) = (&s.centered, &place) {
            even(&views[l.view], s, l.k, l.ends)?;
        }
        let looked = match &place {
            Some(l) if s.count > 1 && !turned => counted(views, s, l)?,
            _ => false,
        };
        out.extend(said_of(s, looked));
    }
    Ok(out)
}
