//! What stands in the file and the steps do not go by: it is named, and a depth that no hole has is a question (#78).
//! Provenance: original code.

use super::all_through::{doubt, says_all_through};
use super::flat::says_thickness;
use super::num::{plain, sizes_in};
use super::steps::Step;
use super::views::Chosen;
use super::{Given, Res, stop};
use crate::file::{About, File, Kind};
use crate::short;
use std::collections::BTreeSet;

/// The sizes that the steps go by.
pub fn used_in(steps: &[Step]) -> BTreeSet<usize> {
    let texts = steps.iter().map(|s| s.1.to_string());
    texts
        .flat_map(|t| sizes_in(&t).collect::<Vec<_>>())
        .collect()
}

/// Every depth has to be that of a hole, or say it once more.
pub fn each_depth_used(sizes: &[Given], steps: &[Step]) -> Res<()> {
    let used = used_in(steps);
    let deep = || sizes.iter().filter_map(|s| Some((s, s.depth.as_ref()?)));
    let known = |s: &Given, value: f64| {
        let same = |o: &Given| (o.kind, o.value) == (s.kind, s.value);
        deep().any(|(o, d)| used.contains(&d.size) && d.value == value && same(o))
    };
    match deep().find(|(s, d)| !known(s, d.value)) {
        None => Ok(()),
        Some((s, d)) => {
            let about = format!("{{{}}} at {}", d.size, s.name());
            Err(stop("a depth that no hole of the part has", &about))
        }
    }
}

/// What stands in the file and is not built.
/// `aside`: what is said about the sizes for reference (aside.rs). `taken`: what was taken for the holes.
pub fn left_out(
    file: &File,
    chosen: &Chosen,
    sizes: &[Given],
    aside: Vec<String>,
    steps: &[Step],
    taken: &[String],
) -> Vec<String> {
    let mut out = chosen.told.clone();
    // The text why ALL HOLES THROUGH does not count is named here, and nowhere else.
    let doubt = doubt(file, taken);
    let named = doubt.as_ref().and_then(|d| d.at);
    out.extend(doubt.map(|d| d.row));
    for (i, d) in file.dimensions.iter().enumerate() {
        if sizes.iter().any(|s| s.size == i) || chosen.skip.contains(&i) || named == Some(i) {
            continue;
        }
        let text = plain(&short(d.text.as_deref().unwrap_or(""), 60));
        // The holes go by it.
        let is_used = says_all_through(&text) && sizes.iter().any(|s| s.noted);
        if d.kind == Kind::Note && d.about != Some(About::Depth) && !is_used {
            out.push(format!("the note \"{text}\""));
        }
    }
    // Only at a hole THRU says something that the builder goes by. The thickness of a flat plate has it from the person.
    let is_plate = |s: &Given| file.plate.is_some() && says_thickness(&file.dimensions[s.size]);
    for s in sizes
        .iter()
        .filter(|s| s.through && s.kind != Kind::Diameter && !is_plate(s))
    {
        out.push(format!("\"THRU\" beside {}", s.name()));
    }
    for s in sizes.iter().filter(|s| named != Some(s.size)) {
        if let Some(words) = &s.other {
            out.push(format!("\"{}\" beside {}", short(words, 60), s.name()));
        }
    }
    out.extend(aside);
    let used = used_in(steps);
    let all = sizes
        .iter()
        .flat_map(|s| [Some(s.size), s.depth.as_ref().map(|d| d.size)]);
    let idle: Vec<String> = all
        .flatten()
        .filter(|i| !used.contains(i))
        .map(|i| format!("{{{i}}}"))
        .collect();
    if !idle.is_empty() {
        out.push(format!(
            "a change of {}: that follows from the other sizes, and the part does not go by it",
            idle.join(", ")
        ));
    }
    out
}
