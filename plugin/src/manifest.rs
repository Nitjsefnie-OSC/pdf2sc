//! plugin.json, made from the same constants as the code.
//! Provenance: original code; the fields are SolidCraft's (docs/plugins.md, v0.68.0).

use crate::panel;
use serde_json::{Value, json};

pub const ID: &str = "pdf2sc";
/// Where SolidCraft looks for a newer release (its docs/plugins.md, "Updates").
const REPOSITORY: &str = "mkinney/pdf2sc";
/// The newest stable SolidCraft, the only one that the plugin is tested with (docs/decisions/7-release.md).
const MIN_HOST_VERSION: &str = "0.75.0";
/// All that the plugin may do to a design: parameters, a new body from sketches, and measuring. None of them is in
/// a permission group. `solid.box` and `timeline.delete` are for the look at a section (assemble.rs).
const COMMANDS: [&str; 17] = [
    "parameters.list",
    "parameters.add",
    "parameters.change",
    "sketch.create",
    "sketch.line",
    "sketch.arc.center_point",
    "sketch.circle.center",
    "sketch.dimension",
    "sketch.dimension_tolerance",
    "sketch.finish",
    "solid.extrude",
    "solid.revolve",
    "solid.box",
    "timeline.delete",
    "inspect.measure",
    "component.list",
    "drawing.view.snapshot",
];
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
                "description": "It is called after your drawing, such as plate.pdf2sc.json. Look in the folder for the newest one: when you save a second time, the browser adds a number to the name, such as plate.pdf2sc (1).json."
            },
            "text": {
                "type": "string", "title": "Or paste its text",
                "description": "Instead of a folder: open the file in a text editor, copy everything and paste it here."
            },
            "views": {
                "type": "string", "title": "Which views",
                "description": "Leave it empty when the sheet has one part. With several parts on it the panel lists the views with their numbers: open the file again and type those of one part here, such as 1, 3."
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
        {"name": "build", "effect": "edit", "input_schema": schema(
            "Build the part", "Builds the part as the panel says it, as a new body whose sizes are the parameters.", json!({}))},
    ]);
    json!({
        "id": ID,
        "name": "pdf2sc: a part from a drawing",
        "version": version,
        "description": "Makes the sizes that you confirmed on the pdf2sc web page named parameters of the open design, and builds plates, brackets and turned parts from them. You see first what will be made and what not.",
        "min_host_version": MIN_HOST_VERSION,
        "updates": {"github": REPOSITORY},
        "capabilities": ["commands@0.2", "ui@0.1", "forms@0.1", "user-storage@0.1", "design@0.1", "folders@0.1"],
        "runtime": {
            "module": format!("{ID}.wasm"),
            "commands": COMMANDS,
            // Within SolidCraft's own ceilings, so that there is nothing more to approve.
            "limits": {"fuel": 50_000_000_000_u64, "memory_mib": 128, "deadline_ms": 30_000, "host_calls": 256},
            "entries": entries,
            "ui": panel::declarations(),
        }
    })
}
