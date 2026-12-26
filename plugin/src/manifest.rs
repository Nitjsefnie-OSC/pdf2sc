//! plugin.json, made from the same constants as the code.
//! Provenance: original code; the fields are SolidCraft's (docs/plugins.md, v0.68.0).

use crate::panel;
use serde_json::{Value, json};

pub const ID: &str = "pdf2sc";
/// The version that the plugin is built and tested with.
const MIN_HOST_VERSION: &str = "0.68.0";
/// All that the plugin may do to a design. None of them is in a permission group.
const COMMANDS: [&str; 3] = ["parameters.list", "parameters.add", "parameters.change"];
const ICON: &str = "icons/pdf2sc.svg";
/// The form's field for the folder. SolidCraft uses the same word for the right to read it.
pub const FOLDER: &str = "folder";
fn schema(title: &str, text: &str, properties: Value) -> Value {
    json!({
        "type": "object",
        "title": title,
        "description": text,
        "additionalProperties": true,
        "x-solidcraft-icon": ICON,
        "x-solidcraft-field-order": "declared",
        "properties": properties,
    })
}

pub fn manifest(version: &str) -> Value {
    let mut open = schema(
        "Open sizes from a drawing",
        "Opens the file that the pdf2sc web page saved and shows its sizes in a table. The design is not changed yet.",
        json!({
            FOLDER: {
                "type": "string", "format": "directory", "x-solidcraft-grant": "read",
                "title": "Folder of the file",
                "description": "Press Browse and choose the folder where the file is, often Downloads. SolidCraft lets the plugin read this whole folder, for this one time. The plugin opens only the file that you name."
            },
            "file": {
                "type": "string", "title": "Name of the file",
                "description": "Such as drawing.pdf2sc.json. Look in the folder for the newest one: when you save a second time, the browser adds a number to the name, such as drawing.pdf2sc (1).json."
            },
            "text": {
                "type": "string", "title": "Or paste its text",
                "description": "Instead of a folder: open the file in a text editor, copy everything and paste it here."
            },
        }),
    );
    open["x-solidcraft-submit-label"] = json!("Show the sizes");
    open["x-solidcraft-preview"] = json!(false);
    let row = json!({"type": "string", "title": "Row"});
    let entries = json!([
        {"name": "open", "effect": "edit", "input_schema": open,
         "slots": [{"kind": "ribbon", "name": "Model", "label": "Sizes from a drawing"}]},
        {"name": "tick", "effect": "edit", "input_schema": schema(
            "Tick or untick a size", "Only ticked sizes become parameters.", json!({"row": row}))},
        {"name": "rename", "effect": "edit", "input_schema": schema(
            "Rename a size", "Only letters, digits and _, such as plate_length.",
            json!({"name": {"type": "string", "title": "Name of the parameter"}}))},
        {"name": "make", "effect": "edit", "input_schema": schema(
            "Make parameters", "Makes the ticked sizes parameters of the open design.", json!({}))},
    ]);
    json!({
        "id": ID,
        "name": "pdf2sc: sizes from a drawing",
        "version": version,
        "description": "Makes the sizes that you confirmed on the pdf2sc web page named parameters of the open design. You see them in a table first. It draws nothing.",
        "min_host_version": MIN_HOST_VERSION,
        "capabilities": ["commands@0.2", "ui@0.1", "forms@0.1", "user-storage@0.1", "design@0.1", "folders@0.1"],
        "runtime": {
            "module": format!("{ID}.wasm"),
            "commands": COMMANDS,
            // Within SolidCraft's own ceilings, so that there is nothing more to approve.
            "limits": {"fuel": 5_000_000_000_u64, "memory_mib": 64, "deadline_ms": 10_000, "host_calls": 256},
            "entries": entries,
            "ui": panel::declarations(),
        }
    })
}
