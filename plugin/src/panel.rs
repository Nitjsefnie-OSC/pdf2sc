//! The panel beside the design: four buttons, a line that says what happened, and the table. The same
//! constants make plugin.json's `runtime.ui` and the component's `describe`, so the two cannot drift.
//! Provenance: original code; the declarations are SolidCraft's (docs/plugins.md, Docked panels, v0.68.0).

use crate::table::{Call, Row};
use serde_json::{Value, json};

pub const PANEL: &str = "pdf2sc";
pub const TITLE: &str = "Sizes from a drawing";
/// Its opening height, in points.
pub const HEIGHT: f64 = 420.0;
/// (entry, label)
pub const BUTTONS: [(&str, &str); 4] = [
    ("open", "Open a file"),
    ("tick", "Tick or untick"),
    ("rename", "Rename"),
    ("make", "Make parameters"),
];
pub const STATUS: &str = "/status";
/// (key, label)
pub const STATUS_COLUMN: (&str, &str) = ("text", "What happened");
pub const SIZES: &str = "/sizes";
pub const COLUMNS: [(&str, &str); 5] = [
    ("take", "Take it?"),
    ("name", "Name"),
    ("size", "On the drawing"),
    ("design", "In the design"),
    ("remark", "Look at this"),
];
/// The entry that a double-click on a row runs. One click only picks the row for the buttons.
pub const ON_EDIT: &str = "tick";

pub fn declarations() -> Value {
    let column = |(key, label): &(&str, &str)| json!({"key": key, "label": label, "unit": null});
    let buttons =
        BUTTONS.map(|(entry, label)| json!({"label": label, "icon": null, "entry": entry}));
    json!({"ui_version": 1, "workspaces": [], "panels": [{
        "id": PANEL,
        "title": TITLE,
        "zones": ["right", "bottom"],
        "default_height": HEIGHT,
        "initially_visible": false,
        "layout": {"root": 0, "nodes": [
            {"widget": {"group": [1, 2, 3]}},
            {"widget": {"toolbar": buttons}},
            {"widget": {"table": {"bind": STATUS, "row_id": "id", "columns": [column(&STATUS_COLUMN)],
                "select": "none", "on_select": null, "on_edit": null}}},
            {"widget": {"table": {"bind": SIZES, "row_id": "id",
                "columns": COLUMNS.iter().map(column).collect::<Vec<_>>(),
                "select": "single", "on_select": null, "on_edit": ON_EDIT}}},
        ]}
    }]})
}

fn take(row: &Row) -> &'static str {
    match (&row.call, row.ticked) {
        (None, _) => "-",
        (Some(_), true) => "YES",
        (Some(_), false) => "no",
    }
}

/// (path, text) of the status line.
pub fn status_cells(status: &str) -> Vec<(String, String)> {
    vec![
        (format!("{STATUS}/0/id"), "status".into()),
        (format!("{STATUS}/0/{}", STATUS_COLUMN.0), status.into()),
    ]
}

/// (path, text) of every cell.
pub fn cells(rows: &[Row], status: &str) -> Vec<(String, String)> {
    let mut out = status_cells(status);
    for (i, r) in rows.iter().enumerate() {
        let row = [
            ("id", r.id.as_str()),
            ("take", take(r)),
            ("name", &r.name),
            ("size", &r.size),
            ("design", &r.design),
            ("remark", &r.remark),
        ];
        out.extend(row.map(|(key, text)| (format!("{SIZES}/{i}/{key}"), text.to_string())));
    }
    out
}

/// The rows as an entry replies them, for scripts and tests.
pub fn reply(rows: &[Row], status: &str) -> Value {
    let rows: Vec<Value> = rows
        .iter()
        .map(|r| json!({"id": r.id, "take": take(r), "name": r.name, "size": r.size, "design": r.design, "remark": r.remark}))
        .collect();
    json!({"done": true, "status": status, "rows": rows})
}

fn sizes(n: usize) -> String {
    format!("{n} {}", if n == 1 { "size" } else { "sizes" })
}

/// How many rows are not taken and are not in the design either: their remark says why.
fn left(rows: &[Row]) -> String {
    let n = rows
        .iter()
        .filter(|r| !r.ticked && !r.name.is_empty() && r.design.is_empty())
        .count();
    match n {
        0 => String::new(),
        n => format!(" {} not taken: read the last column.", sizes(n)),
    }
}

pub fn opened(rows: &[Row], drawing: &str) -> String {
    let from = if drawing.is_empty() {
        String::new()
    } else {
        format!(" from {drawing}")
    };
    let ticked = rows.iter().filter(|r| r.ticked).count();
    let differ = rows
        .iter()
        .filter(|r| r.call.is_some() && !r.design.is_empty())
        .count();
    let mut text = format!("Opened{from}. {} ticked.", sizes(ticked));
    if differ > 0 {
        text += &format!(
            " {} different in the design: tick what should change.",
            sizes(differ)
        );
    }
    text += &left(rows);
    if ticked > 0 {
        text += " Then press Make parameters.";
    }
    text
}

/// `failed`: the features that SolidCraft could not build again with the new sizes.
pub fn made(calls: &[Call], rows: &[Row], failed: &[String]) -> String {
    let added = calls
        .iter()
        .filter(|c| c.command == "parameters.add")
        .count();
    let mut text = format!("{} made", sizes(added));
    if calls.len() > added {
        text += &format!(", {} changed", sizes(calls.len() - added));
    }
    text += ". One Undo takes it back.";
    if !failed.is_empty() {
        text += &format!(
            " SolidCraft could not build these again: {}.",
            failed.join(", ")
        );
    }
    text + &left(rows)
}

/// Whether `params` are a click in the panel.
pub fn is_click(params: &Value) -> bool {
    params.get("panel").and_then(Value::as_str) == Some(PANEL)
}

/// The row that a click or a caller names.
pub fn picked(params: &Value) -> Result<&str, String> {
    let row = params.get("row").and_then(Value::as_str).unwrap_or("");
    if row.is_empty() {
        Err("Click a row of the table first.".into())
    } else {
        Ok(row)
    }
}
