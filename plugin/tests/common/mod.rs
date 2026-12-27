//! A file, the table of it, and a design that takes its calls, for the tests beside this folder.
//! Provenance: original code.
#![allow(dead_code)] // each test program uses a part of it

pub mod sheet;

use pdf2sc_plugin::design::Parameter;
use pdf2sc_plugin::file::read;
use pdf2sc_plugin::kept::Kept;
use pdf2sc_plugin::table::{self, Row};
use serde_json::{Value, json};

pub fn plate() -> Value {
    serde_json::from_str(include_str!("../../../format/examples/plate.pdf2sc.json")).unwrap()
}

/// The plate as a page from before the keys saved it.
pub fn old_plate() -> Value {
    let mut file = plate();
    for d in file["dimensions"].as_array_mut().unwrap() {
        d.as_object_mut().unwrap().remove("key");
    }
    file
}

pub fn set(d: &mut Value, fields: Value) {
    for (k, v) in fields.as_object().unwrap() {
        d[k] = v.clone();
    }
}

pub fn open(file: &Value, design: &[Parameter]) -> (Kept, Vec<Row>) {
    let mut kept = Kept::new(read(file.to_string().as_bytes()).ok().unwrap(), None);
    table::start(&mut kept, design);
    let rows = table::rows(&kept, design);
    (kept, rows)
}

/// What the panel says about the part.
pub fn told(file: &Value) -> String {
    let (kept, rows) = open(file, &[]);
    pdf2sc_plugin::part::lines(&kept, &rows).join("\n")
}

/// The line that begins so.
pub fn after<'a>(text: &'a str, start: &str) -> &'a str {
    let line = text.lines().find_map(|l| l.strip_prefix(start));
    line.unwrap_or_default()
}

/// The design after the ticked rows are made.
pub fn make(kept: &mut Kept, design: &[Parameter]) -> Vec<Parameter> {
    let mut out = design.to_vec();
    for c in table::calls(kept, design).unwrap() {
        let text = |k: &str| c.args[k].as_str().map(String::from);
        let name = text("name").unwrap();
        let old = out.iter().position(|p| p.name == name);
        let (expression, unit, value) = match (text("expression"), old) {
            (Some(expression), _) => (expression, text("unit").unwrap(), c.value),
            (None, Some(i)) => (out[i].expression.clone(), out[i].unit.clone(), out[i].value),
            (None, None) => panic!("a new parameter without a number"),
        };
        let p = Parameter::new(
            &name,
            &expression,
            value,
            &unit,
            &text("comment").unwrap(),
            true,
        );
        match old {
            Some(i) => out[i] = p,
            None => out.push(p),
        }
    }
    out
}

pub fn made(file: &Value) -> Vec<Parameter> {
    make(&mut open(file, &[]).0, &[])
}

/// The plate with the lines of its drawing.
pub fn plate_with_lines() -> Value {
    serde_json::from_str(include_str!(
        "../../../format/examples/plate-with-lines.pdf2sc.json"
    ))
    .unwrap()
}

/// More lines of one kind on this sheet.
pub fn draw(file: &mut Value, width: f64, dash: &str, lines: &[[f64; 4]], arcs: &[[f64; 5]]) {
    let group = json!({"width": width, "dash": dash, "lines": lines, "arcs": arcs});
    let all = file["drawing"]["lines"].as_array_mut().unwrap();
    all.push(group);
}

/// One more size, and its number.
pub fn size(
    file: &mut Value,
    kind: &str,
    value: f64,
    points: &[[f64; 2]],
    words: Option<&str>,
) -> usize {
    let mut one = plate_with_lines()["dimensions"][0].clone();
    let all = file["dimensions"].as_array_mut().unwrap();
    let n = all.len() + 1;
    let sign = if kind == "diameter" { "Ø" } else { "" };
    for (key, new) in [
        ("id", json!(format!("d{n}"))),
        ("key", json!(format!("{n:016x}"))),
        ("kind", json!(kind)),
        ("text", json!(format!("{sign}{value}"))),
        ("value", json!(value)),
        ("points", json!(points)),
        ("words", json!(words)),
    ] {
        one[key] = new;
    }
    all.push(one);
    n - 1
}

/// A note about the depth of this size.
pub fn depth(file: &mut Value, text: &str, of: usize) {
    let mut note = plate_with_lines()["dimensions"][9].clone();
    let all = file["dimensions"].as_array_mut().unwrap();
    let n = all.len() + 1;
    note["id"] = json!(format!("d{n}"));
    note["key"] = json!(format!("{n:016x}"));
    note["text"] = json!(text);
    note["belongs_to"] = all[of]["id"].clone();
    all.push(note);
}
