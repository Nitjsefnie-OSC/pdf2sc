//! The table: each size of the file beside what the open design has, what the person should know about it,
//! and what a tick would do. Nothing is changed that the table did not show.
//! Provenance: original code.

use crate::comment;
use crate::design::Parameter;
use crate::file::{Kind, Unit};
use crate::kept::{Kept, Size};
use crate::{names, number, short};
use serde_json::{Value, json};
use std::collections::HashSet;

/// What the design has of a size.
enum Found<'a> {
    Nothing,
    /// The parameter that was made from this dimension.
    Ours(&'a Parameter),
    /// A parameter that has the name and was made by pdf2sc from another drawing.
    OtherDrawing(&'a Parameter),
    /// The name is in use for something else. It is never changed.
    Taken(&'a Parameter),
}

/// One call to SolidCraft that a tick stands for.
#[derive(Clone, Debug, PartialEq)]
pub struct Call {
    pub command: &'static str,
    pub args: Value,
    /// The value that SolidCraft must give back, in mm or degrees.
    pub value: Option<f64>,
}

pub struct Row {
    pub id: String,
    pub name: String,
    pub size: String,
    pub design: String,
    pub remark: String,
    pub ticked: bool,
    /// What Make parameters does when it is ticked; none when it cannot be ticked.
    pub call: Option<Call>,
}

impl Row {
    /// What a tick is for: when this has changed, the person has to look again.
    fn seen(&self) -> String {
        short(&format!("{} {}", self.design, self.remark), 160)
    }
}

fn find<'a>(kept: &Kept, size: &Size, design: &'a [Parameter]) -> Found<'a> {
    let ours = |p: &&Parameter| {
        p.mark()
            .is_some_and(|m| m.hash == kept.hash && m.id == size.id)
    };
    if let Some(p) = design.iter().find(ours) {
        return Found::Ours(p);
    }
    match design.iter().find(|p| size.name.as_ref() == Some(&p.name)) {
        None => Found::Nothing,
        Some(p) if p.mark().is_some_and(|m| m.hash != kept.hash) => Found::OtherDrawing(p),
        Some(p) => Found::Taken(p),
    }
}

/// How the design writes the parameter's value.
fn written(p: &Parameter) -> String {
    let bare = p.expression.trim().parse::<f64>().is_ok();
    let unit = if bare {
        format!(" {}", p.unit)
    } else {
        String::new()
    };
    short(&format!("{}{unit}", p.expression), 60)
}

/// The expression, value in mm or degrees, and remark of a size that can be taken; else why not.
fn usable(size: &Size) -> Result<(String, f64, Unit, Option<String>), String> {
    if size.kind == Kind::Note {
        return Err("A note, not a size.".into());
    }
    let (Some(value), Some(unit), Some(text)) = (size.value, size.unit, &size.text) else {
        return Err("The number is missing. Add it on the web page.".into());
    };
    let read = number::size(text, value, size.kind, unit)?;
    if !size.confirmed {
        return Err("Nobody has confirmed it. Confirm it on the web page.".into());
    }
    Ok((read.expression, value * unit.factor(), unit, read.remark))
}

/// What stands on the drawing, with its tolerance.
fn shown(size: &Size) -> String {
    let text = size.text.as_deref().unwrap_or("?");
    let (Some(value), Some(unit)) = (size.value, size.unit) else {
        return short(text, 60);
    };
    let plain = number::size(text, value, size.kind, unit)
        .map_or_else(|_| format!("{value} {}", unit.sign()), |s| s.expression);
    let sign = match size.kind {
        Kind::Diameter => "Ø",
        Kind::Radius => "R",
        _ => "",
    };
    let tolerance = size
        .tolerance
        .map_or(String::new(), |t| format!(" {}", comment::tolerance(t)));
    format!("{sign}{plain}{tolerance}")
}

fn row(kept: &Kept, size: &Size, design: &[Parameter]) -> Row {
    let found = find(kept, size, design);
    let usable = usable(size);
    let mut name = size.name.clone().unwrap_or_default();
    let mut in_design = String::new();
    let mut remarks: Vec<String> = Vec::new();
    let mut call = None;
    if let Found::Ours(p) = found {
        name.clone_from(&p.name);
    }
    if let Found::Ours(p) | Found::OtherDrawing(p) | Found::Taken(p) = found {
        in_design = written(p);
    }
    match (&usable, found) {
        (Err(why), _) => remarks.push(why.clone()),
        (Ok(_), Found::Taken(_)) => remarks.push(
            "The design uses this name for something else. Click the row and press Rename.".into(),
        ),
        (Ok((expression, value, unit, _)), Found::Nothing) => {
            let mark = comment::mark(size, &kept.hash, &kept.drawing);
            call = Some(Call {
                command: "parameters.add",
                args: json!({"name": name, "expression": expression, "unit": unit.sign(), "comment": mark}),
                value: Some(*value),
            });
        }
        (Ok((expression, value, unit, _)), Found::Ours(p) | Found::OtherDrawing(p)) => {
            let other = p.mark().is_some_and(|m| m.hash != kept.hash);
            let mark = comment::mark(size, &kept.hash, &kept.drawing);
            let note = comment::put(&p.comment, &mark);
            let near = |v: f64| (v - value).abs() <= 1e-9 * value;
            let fits = if *unit == Unit::Degree {
                p.is_angle()
            } else {
                p.is_length()
            };
            if !fits {
                remarks.push(
                    "In the design it is another kind of size. Delete it there first.".into(),
                );
            } else if !p.value.is_some_and(near) {
                remarks.push(if other {
                    "The design has this name from another drawing. Tick it to change it.".into()
                } else {
                    "Different in the design. Tick it to change it.".to_string()
                });
                call = Some(Call {
                    command: "parameters.change",
                    args: json!({"name": p.name, "expression": expression, "unit": unit.sign(), "comment": note}),
                    value: Some(*value),
                });
            } else if note != p.comment {
                remarks.push("Same size, but its comment in the design is different. Tick it to renew the comment.".into());
                call = Some(Call {
                    command: "parameters.change",
                    args: json!({"name": p.name, "comment": note}),
                    value: None,
                });
            } else {
                remarks.push("In the design already.".into());
            }
        }
    }
    if size.doubtful && size.kind != Kind::Note {
        remarks.push("Marked as doubtful: look at the drawing again.".into());
    }
    if let Ok((_, _, _, Some(remark))) = usable {
        remarks.push(remark);
    }
    if let Some(first) = &size.first {
        remarks.push(format!("Corrected: first read as \"{first}\"."));
    }
    if size.count > 1 {
        remarks.push(format!("{} times on the part.", size.count));
    }
    Row {
        id: size.id.clone(),
        name: if size.kind == Kind::Note {
            String::new()
        } else {
            name
        },
        size: shown(size),
        design: in_design,
        remark: remarks.join(" "),
        ticked: size.ticked && call.is_some(),
        call,
    }
}

/// The rows of the file, then the parameters of the same drawing that the file no longer has.
pub fn rows(kept: &Kept, design: &[Parameter]) -> Vec<Row> {
    let mut rows: Vec<Row> = kept.sizes.iter().map(|s| row(kept, s, design)).collect();
    let gone = |p: &&Parameter| {
        p.mark()
            .is_some_and(|m| m.hash == kept.hash && kept.sizes.iter().all(|s| s.id != m.id))
    };
    rows.extend(design.iter().filter(gone).enumerate().map(|(i, p)| Row {
        id: format!("gone {i}"),
        name: p.name.clone(),
        size: String::new(),
        design: written(p),
        remark: "Not in the file any more. It stays in the design.".into(),
        ticked: false,
        call: None,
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

/// Gives each size its name and ticks those that are confirmed, certain and new.
pub fn start(kept: &mut Kept, design: &[Parameter]) {
    let mut used: HashSet<String> = design
        .iter()
        .filter(|p| p.mark().is_some_and(|m| m.hash == kept.hash))
        .map(|p| p.name.clone())
        .collect();
    let mut counts = [0; 5];
    for i in 0..kept.sizes.len() {
        let size = &kept.sizes[i];
        let kind = size.kind;
        counts[kind as usize] += 1;
        let name = match find(kept, size, design) {
            Found::Ours(p) => p.name.clone(),
            _ => names::free(
                names::propose(size.name.as_deref(), kind, counts[kind as usize]),
                &used,
            ),
        };
        if kind != Kind::Note {
            used.insert(name.clone());
        }
        kept.sizes[i].name = Some(name);
    }
    let new: Vec<bool> = rows(kept, design)
        .iter()
        .map(|r| {
            r.call
                .as_ref()
                .is_some_and(|c| c.command == "parameters.add")
        })
        .collect();
    for (size, new) in kept.sizes.iter_mut().zip(new) {
        size.ticked = new && !size.doubtful;
    }
    remember(kept, design);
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
    let row = row(kept, &kept.sizes[i], design);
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

/// Gives a size another name before it is made. A size that can be taken is ticked then.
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
    kept.sizes[i].name = Some(name.into());
    let row = row(kept, &kept.sizes[i], design);
    kept.sizes[i].ticked = row.call.is_some();
    kept.sizes[i].seen = row.seen();
    let ticked = if row.call.is_some() {
        " and is ticked"
    } else {
        ""
    };
    Ok(format!("{old} is now {name}{ticked}."))
}

/// The calls of the ticked rows. When the design has changed since the table was shown, the rows that
/// differ lose their tick and nothing is done.
pub fn calls(kept: &mut Kept, design: &[Parameter]) -> Result<Vec<Call>, String> {
    let rows = rows(kept, design);
    let mut calls = Vec::new();
    let mut stale = Vec::new();
    for (size, row) in kept.sizes.iter_mut().zip(rows) {
        if !size.ticked {
            continue;
        }
        if size.seen == row.seen()
            && let Some(call) = row.call
        {
            calls.push(call);
        } else {
            size.ticked = false;
            stale.push(row.name);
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
