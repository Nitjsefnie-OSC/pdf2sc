//! The table: the rows of all sizes, and what a tick, a new name and Make parameters do with them.
//! Nothing is changed that the table did not show.
//! Provenance: original code.

use crate::build::stop;
use crate::design::Parameter;
use crate::file::{File, Kind};
use crate::found::{Found, find, is_gone, is_reserved};
use crate::kept::{Kept, Size};
use crate::part::Part;
pub use crate::row::{Call, Row};
use crate::row::{row, written};
use crate::{names, short};
use std::collections::HashSet;

fn gone<'a>(kept: &Kept, design: &'a [Parameter]) -> Vec<&'a Parameter> {
    design.iter().filter(|p| is_gone(kept, p)).collect()
}

fn one_row(kept: &Kept, i: usize, design: &[Parameter]) -> Row {
    row(kept, &kept.sizes[i], design, &gone(kept, design))
}

/// The rows of the file, then the parameters of the same page that the file does not have.
pub fn rows(kept: &Kept, design: &[Parameter]) -> Vec<Row> {
    let gone = gone(kept, design);
    let mut rows: Vec<Row> = kept
        .sizes
        .iter()
        .map(|s| row(kept, s, design, &gone))
        .collect();
    let shown: HashSet<String> = rows.iter().filter_map(|r| r.leads.clone()).collect();
    let gone = gone.into_iter().filter(|p| !shown.contains(&p.name));
    rows.extend(gone.enumerate().map(|(i, p)| Row {
        id: format!("gone {i}"),
        name: p.name.clone(),
        design: written(p, None),
        remark: "Made from this page before, but not in this file. It stays in the design.".into(),
        gone: true,
        ..Row::default()
    }));
    rows
}

/// Remembers what the table shows now, so that a tick is for this and for nothing else.
fn remember(kept: &mut Kept, design: &[Parameter]) {
    let rows = rows(kept, design);
    for (size, row) in kept.sizes.iter_mut().zip(rows) {
        size.ticked = row.ticked;
        size.seen = row.seen();
    }
}

/// Gives each size its name and ticks those that are confirmed, new, and without an open question.
pub fn start(kept: &mut Kept, design: &[Parameter]) {
    for size in &mut kept.sizes {
        (size.name, size.own) = (None, false);
    }
    let mut used: HashSet<String> = design
        .iter()
        .filter(|p| is_reserved(kept, p))
        .map(|p| p.name.clone())
        .collect();
    let mut counts = [0; 5];
    for i in 0..kept.sizes.len() {
        let size = &kept.sizes[i];
        let kind = size.kind;
        counts[kind as usize] += 1;
        let role = match &kept.part {
            Part::Can(plan) => plan.roles.get(&i).map(String::as_str),
            Part::Cannot(_) => None,
        };
        let name = names::propose(size.words.as_deref(), role, kind, counts[kind as usize]);
        let name = match find(kept, size, design) {
            Found::Ours(p) | Found::Elsewhere(p, _) => p.name.clone(),
            Found::Maybe(p) if p.name == name => name,
            _ => names::free(name, &used),
        };
        if kind != Kind::Note {
            used.insert(name.clone());
        }
        kept.sizes[i].name = Some(name);
    }
    let rows = rows(kept, design);
    for (size, row) in kept.sizes.iter_mut().zip(rows) {
        size.ticked = row.is_new() && !row.ask;
    }
    remember(kept, design);
}

/// The table of a file that was just opened, with the plan of its part or why there is none. The web page asks the same
/// (page/), so what the plugin answers here is what the page says before the file is saved.
pub fn opened(file: File, id: Option<String>, design: &[Parameter]) -> Kept {
    let mut kept = Kept::new(file, id);
    start(&mut kept, design);
    if kept.save().is_err() {
        // The table is what counts: a drawing with very many lines leaves no room for the plan of its part.
        kept.part = Part::Cannot(stop("more lines than the plugin can keep", ""));
    }
    kept
}

fn place(kept: &Kept, id: &str) -> Result<usize, String> {
    let gone = "This row is not a size of the file.";
    kept.sizes
        .iter()
        .position(|s| s.id == id)
        .ok_or_else(|| gone.into())
}

/// Ticks or unticks a row. Gives the status, or why the row cannot be ticked.
pub fn tick(kept: &mut Kept, design: &[Parameter], id: &str) -> Result<String, String> {
    let i = place(kept, id)?;
    let row = one_row(kept, i, design);
    if row.call.is_none() {
        return Err(format!("{} cannot be ticked. {}", row.name, row.remark)
            .trim()
            .into());
    }
    let on = !kept.sizes[i].ticked;
    kept.sizes[i].ticked = on;
    kept.sizes[i].seen = row.seen();
    Ok(format!(
        "{} is {}.",
        row.name,
        if on { "ticked" } else { "not ticked" }
    ))
}

/// The name that the Rename form starts with, or why the row has none to change.
pub fn name_of(kept: &Kept, design: &[Parameter], id: &str) -> Result<String, String> {
    let size = &kept.sizes[place(kept, id)?];
    if size.kind == Kind::Note {
        return Err("A note has no name.".into());
    }
    if let Found::Ours(p) = find(kept, size, design) {
        return Err(format!(
            "{} is in the design already. Rename it there, in SolidCraft's Parameters window.",
            p.name
        ));
    }
    Ok(size.name.clone().unwrap_or_default())
}

/// Gives a size another name before it is made. It is a size of its own then, also when the design had
/// one that it could have been. The tick stays as it was: a new name is no look at the number.
pub fn rename(
    kept: &mut Kept,
    design: &[Parameter],
    id: &str,
    name: &str,
) -> Result<String, String> {
    let old = name_of(kept, design, id)?;
    let i = place(kept, id)?;
    names::check(name)?;
    let other =
        |(k, s): (usize, &Size)| k != i && s.kind != Kind::Note && s.name.as_deref() == Some(name);
    if design.iter().any(|p| p.name == name) {
        return Err(format!(
            "The design has a parameter {name} already. Choose another name."
        ));
    }
    if kept.sizes.iter().enumerate().any(other) {
        return Err(format!(
            "Another row of the table has the name {name}. Choose another name."
        ));
    }
    let was_new = one_row(kept, i, design).is_new();
    let size = &mut kept.sizes[i];
    size.name = Some(name.into());
    size.own = true;
    size.ticked &= was_new; // a tick to change the other parameter is no tick for a new one
    let row = one_row(kept, i, design);
    kept.sizes[i].ticked = row.ticked;
    kept.sizes[i].seen = row.seen();
    Ok(format!(
        "{old} is now {name}. {}",
        match (&row.call, row.ticked) {
            (None, _) => "It cannot be ticked: read the last column.",
            (_, true) => "It is ticked.",
            (_, false) => "It is not ticked: double-click it if you want it.",
        }
    ))
}

/// The calls of the ticked rows. When the design has changed since the table was shown, the rows that
/// differ lose their tick and nothing is done.
pub fn calls(kept: &mut Kept, design: &[Parameter]) -> Result<Vec<Call>, String> {
    let rows = rows(kept, design);
    let mut calls: Vec<Call> = Vec::new();
    let mut stale = Vec::new();
    for (size, row) in kept.sizes.iter_mut().zip(rows) {
        if !size.ticked {
            continue;
        }
        let once = |c: &Call| {
            calls
                .iter()
                .all(|other| other.args["name"] != c.args["name"])
        };
        match row.call.clone().filter(once) {
            Some(call) if size.seen == row.seen() => calls.push(call),
            _ => {
                size.ticked = false;
                stale.push(row.name);
            }
        }
    }
    if !stale.is_empty() {
        remember(kept, design);
        return Err(format!(
            "Nothing was changed: the design is different now. Look at {} again and tick what you want.",
            short(&stale.join(", "), 80)
        ));
    }
    if calls.is_empty() {
        return Err("No size is ticked. Double-click a row to tick it.".into());
    }
    Ok(calls)
}

/// After Make parameters: no ticks, and the table as the design is now.
pub fn finish(kept: &mut Kept, design: &[Parameter]) {
    for size in &mut kept.sizes {
        size.ticked = false;
    }
    remember(kept, design);
}
