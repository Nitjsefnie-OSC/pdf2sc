//! A file, the table of it, and a design that takes its calls, for the tests beside this folder.
//! Provenance: original code.
#![allow(dead_code)] // each test program uses a part of it

use pdf2sc_plugin::design::Parameter;
use pdf2sc_plugin::file::read;
use pdf2sc_plugin::kept::Kept;
use pdf2sc_plugin::table::{self, Row};
use serde_json::Value;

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

/// The design after the ticked rows are made.
pub fn make(kept: &mut Kept, design: &[Parameter]) -> Vec<Parameter> {
    let mut out = design.to_vec();
    for c in table::calls(kept, design).unwrap() {
        let text = |k: &str| c.args[k].as_str().map(String::from);
        let name = text("name").unwrap();
        if c.command == "parameters.add" {
            out.push(Parameter {
                name: name.clone(),
                expression: String::new(),
                value: None,
                unit: String::new(),
                comment: String::new(),
                user: true,
            });
        }
        let p = out.iter_mut().find(|p| p.name == name).unwrap();
        p.comment = text("comment").unwrap();
        if let Some(expression) = text("expression") {
            (p.expression, p.unit, p.value) = (expression, text("unit").unwrap(), c.value);
        }
    }
    out
}

pub fn made(file: &Value) -> Vec<Parameter> {
    make(&mut open(file, &[]).0, &[])
}
