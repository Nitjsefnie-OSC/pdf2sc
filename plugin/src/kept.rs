//! What the plugin keeps between two clicks: the sizes of the opened file, with names and ticks. SolidCraft
//! gives a plugin 64 KiB for that, so only what the table needs is kept, with short keys.
//! Provenance: original code; the limits are SolidCraft's (docs/plugins.md, user-storage, v0.68.0).

use crate::comment::HASH;
use crate::file::{File, Kind, Tolerance, Unit};
use crate::short;
use serde::{Deserialize, Serialize};

pub const KEY: &str = "sizes";
/// Of SolidCraft's 65,536 bytes; the rest is for the key and its quotes.
const MAX_BYTES: usize = 64_000;
/// A record of another form is of another version of the plugin, and is not read.
const FORM: u32 = 1;

fn no(b: &bool) -> bool {
    !*b
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Size {
    #[serde(rename = "i")]
    pub id: String,
    #[serde(rename = "k")]
    pub kind: Kind,
    /// The words on the page, until the table gives it a name; then the parameter's name.
    #[serde(rename = "n", default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(rename = "t", default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(rename = "v", default, skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    #[serde(rename = "u", default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<Unit>,
    #[serde(rename = "l", default, skip_serializing_if = "Option::is_none")]
    pub tolerance: Option<Tolerance>,
    #[serde(rename = "c")]
    pub count: u32,
    #[serde(rename = "d", default, skip_serializing_if = "no")]
    pub doubtful: bool,
    #[serde(rename = "y", default, skip_serializing_if = "no")]
    pub confirmed: bool,
    /// The first reading, when a person corrected it.
    #[serde(rename = "f", default, skip_serializing_if = "Option::is_none")]
    pub first: Option<String>,
    #[serde(rename = "x", default, skip_serializing_if = "no")]
    pub ticked: bool,
    /// What the table last said about the design: a tick is for this and for nothing else.
    #[serde(rename = "s", default, skip_serializing_if = "String::is_empty")]
    pub seen: String,
}

#[derive(Serialize, Deserialize)]
pub struct Kept {
    form: u32,
    /// The open design that the table was made for.
    pub design: Option<String>,
    pub hash: String,
    pub drawing: String,
    pub sizes: Vec<Size>,
}

impl Kept {
    pub fn new(file: File, design: Option<String>) -> Self {
        let d = file.drawing;
        let block = d.title_block;
        let drawing = [d.file_name, block.drawing_number, block.part_name]
            .into_iter()
            .flatten()
            .map(|n| short(&n, 80))
            .find(|n| !n.is_empty())
            .unwrap_or_default();
        let sizes = file.dimensions.into_iter().map(|d| Size {
            id: d.id,
            kind: d.kind,
            name: d.name.map(|n| short(&n, 80)).filter(|n| !n.is_empty()),
            text: d.text.map(|t| short(&t, 80)),
            value: d.value,
            unit: d.unit,
            tolerance: d.tolerance,
            count: d.count as u32,
            doubtful: d.doubtful,
            confirmed: d.confirmed,
            first: d.corrected_from.map(|f| {
                let text = f.text.or(f.value.map(|v| v.to_string()));
                short(&text.unwrap_or_else(|| "nothing".into()), 40)
            }),
            ticked: false,
            seen: String::new(),
        });
        Kept {
            form: FORM,
            design,
            hash: d.sha256.chars().take(HASH).collect(),
            drawing,
            sizes: sizes.collect(),
        }
    }

    /// The record as text, or why it cannot be kept.
    pub fn save(&self) -> Result<String, String> {
        match serde_json::to_string(self) {
            Ok(text) if text.len() <= MAX_BYTES => Ok(text),
            Ok(_) => Err("The file has too much text for one table. Split it into two files on the web page.".into()),
            Err(e) => Err(format!("The table cannot be kept: {e}")),
        }
    }

    /// The record that `save` made; none when it is of another version.
    pub fn load(text: &str) -> Option<Self> {
        let kept: Self = serde_json::from_str(text).ok()?;
        (kept.form == FORM && kept.sizes.len() <= crate::MAX_ROWS).then_some(kept)
    }
}
