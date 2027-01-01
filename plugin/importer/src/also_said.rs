//! What else the sheet says with a number, at the mark of each size that was measured because no text gives it (#469). No list of words
//! decides whether `10 PLATE HOT ROLLED` is the thickness: the mark names it, and the person does.
//! Provenance: original code; the rule is docs/decisions/201-assumed.md.

use crate::sizes::Read;
use crate::thick::{has_a_number, is_size, names_stock, says_how_thick, speaks_of_it};
use pdf2sc_plugin::assume::{NO_SIZE, is_measured};
use pdf2sc_plugin::build::all_through::{Note, note};
use pdf2sc_plugin::build::plan::{Which, plan_with};
use pdf2sc_plugin::file::{File, Kind};
use pdf2sc_reader::sizes::{Aside, IN_TABLE, Topic, counts_sheets};

/// So many texts stand in the mark. All of them are behind a row of the report then.
const MOST: usize = 3;
/// The turn of a text with no word for the stock or the thickness.
const OTHERS: u8 = 2;

/// Which is named first.
fn turn(text: &str) -> u8 {
    match text {
        t if names_stock(t) => 0,
        t if says_how_thick(t) => 1,
        _ => OTHERS,
    }
}

/// Whether a field of the title block has a number that can be a size. That of a metal is none: A36, 6061-T6.
fn has_size(field: &str) -> bool {
    let mut words = field.split(|c: char| !(c.is_alphanumeric() || ".,/".contains(c)));
    speaks_of_it(field) || words.any(|w| !w.starts_with(char::is_alphabetic) && is_size(w))
}

/// Whether this text can be meant for a size. What the reader knows as something else is not: it has used it as a field of the title block
/// or as the general tolerance, or says what it is.
fn can_be_size(topic: Topic, [text, why]: &[String; 2]) -> bool {
    let is_open = match topic {
        Topic::Notes | Topic::TitleBlock | Topic::Hidden => true,
        // The others say how exact or how smooth something is.
        Topic::Marks => why == IN_TABLE,
        // 3/8 PLATE, GALVANIZED is a coat and the stock.
        Topic::Works => turn(text) < OTHERS,
        _ => false,
    };
    is_open && has_a_number(text) && !counts_sheets(text)
}

/// All such texts, each once, the likeliest first. `left`: those at the sizes that the builder left out. `used`: the note that gave the
/// thickness. The note that says how deep the holes go is used as well.
fn unused(file: &File, asides: &[Aside], left: &[String], used: Option<&str>) -> Vec<String> {
    let of = |a: &Aside| {
        let its = a.each.iter().filter(|e| can_be_size(a.topic, e));
        its.map(|e| e[0].clone()).collect::<Vec<_>>()
    };
    let left = left.iter().filter(|t| has_a_number(t)).cloned();
    let mut out: Vec<String> = Vec::new();
    for text in asides.iter().flat_map(of).chain(left) {
        if !out.contains(&text) {
            out.push(text);
        }
    }
    let block = &file.drawing.title_block;
    for field in [&block.material, &block.part_name].into_iter().flatten() {
        // MATERIAL: 10 PLATE says it already.
        if has_size(field) && !out.iter().any(|t| t.contains(field)) {
            out.push(field.clone());
        }
    }
    let through = match note(file) {
        Note::Counts(text) => Some(text),
        _ => None,
    };
    out.retain(|t| used != Some(t) && through != Some(t));
    let of_material = |t: &String| block.material.as_ref() == Some(t);
    out.sort_by_key(|t| if of_material(t) { 0 } else { turn(t) });
    out
}

/// `"A", "B" and 2 more`
fn listed(all: &[String]) -> String {
    let mut names: Vec<String> = all.iter().take(MOST).map(|t| format!("\"{t}\"")).collect();
    if all.len() > MOST {
        names.push(format!("{} more", all.len() - MOST));
    }
    match names.split_last() {
        Some((last, before)) if !before.is_empty() => format!("{} and {last}", before.join(", ")),
        _ => names.concat(),
    }
}

/// Puts them to the mark of each measured size. Comes back with the row of the report when a mark has no room for all of them.
pub fn also_said(read: &mut Read, asides: &[Aside], used: Option<&str>) -> Option<[String; 2]> {
    let sizes = read.file.dimensions.iter().enumerate();
    // No text about the stock is an angle.
    let sizes = sizes.filter(|(_, d)| is_measured(d) && d.kind != Kind::Angle);
    let sizes: Vec<(usize, Kind)> = sizes.map(|(i, d)| (i, d.kind)).collect();
    if sizes.is_empty() {
        return None;
    }
    let plan = plan_with(&read.file, Which::None);
    let left = plan.map(|plan| plan.texts).unwrap_or_default();
    let all = unused(&read.file, asides, &left, used);
    if all.is_empty() {
        return None;
    }
    let is_it = if all.len() == 1 {
        "that"
    } else {
        "one of them"
    };
    for (i, kind) in sizes {
        let what = match kind {
            Kind::Diameter => "diameter",
            Kind::Radius => "radius",
            Kind::Note => "depth",
            _ => "length",
        };
        let asked = read.doubts.entry(i).or_default().iter_mut();
        for ask in asked.filter(|q| q.whole.contains(NO_SIZE)) {
            let names = listed(&all);
            ask.whole += &format!(" The sheet also says {names}: is {is_it} this {what}?");
        }
    }
    (all.len() > MOST).then(|| {
        let names: Vec<String> = all.iter().map(|t| format!("\"{t}\"")).collect();
        [
            format!(
                "Check {} texts: one can be a size that was measured",
                all.len()
            ),
            format!("No size uses them: {}.", names.join(", ")),
        ]
    })
}

#[cfg(test)]
#[path = "also_said_tests.rs"]
mod tests;
