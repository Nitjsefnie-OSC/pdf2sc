//! The design: the part from its parameters, and the drawing that it was made from, hidden.
//! Provenance: original code; the fields are those of SolidCraft's design format (crates/doc, v0.75.0), as in the importer.

use crate::features::written;
use crate::part::Built;
use crate::png::Picture;
use pdf2sc_plugin::file::{File, PageUnit};
use serde_json::{Value, json};

/// The design format of SolidCraft 0.75.0. A newer one opens it too; an older one says that it needs an update.
const FORMAT: &str = "solidcraft/104";
/// The drawing does not follow the part, and its name says it.
const NAME: &str = "Original drawing (does not change)";
/// The canvas has the id 1.
const FIRST: u64 = 2;
/// mm between the sheet and the part.
const APART: f64 = 20.0;
/// mm: how long a picture is that does not say how large its paper was, as an A4 sheet.
const LONG: f64 = 297.0;

/// How wide the drawing is on paper, in mm, as the person has turned it.
pub struct Paper {
    wide: f64,
}

impl Paper {
    pub fn new(file: &File) -> Self {
        let page = &file.drawing.page;
        let lies = (file.drawing.turn / 90.0).round() as i64 % 2 != 0;
        let (wide, high) = if lies {
            (page.height, page.width)
        } else {
            (page.width, page.height)
        };
        let mm = match page._unit {
            PageUnit::Pt => 25.4 / 72.0,
            PageUnit::Px => LONG / wide.max(high),
        };
        Paper { wide: wide * mm }
    }
}

pub fn design(built: &Built, paper: &Paper, picture: Option<&Picture>) -> Value {
    let made = written(&built.features, &built.params.names, &built.body, FIRST);
    let params = [built.params.all.as_slice(), &made.params].concat();
    // Left of the part, so that it covers nothing when somebody shows it. A finished part comes alone.
    let left = built.solid.ends[0][0] - APART - paper.wide;
    let canvas = |p: &Picture| {
        let high = paper.wide * f64::from(p.pixels[1]) / f64::from(p.pixels[0]);
        json!({
            "id": 1, "name": NAME, "format": "png", "data": "", "image_blob": p.name, "pixels": p.pixels,
            "plane": {"type": "origin", "name": "XY"}, "center": [left + paper.wide / 2.0, high / 2.0],
            "width": paper.wide, "opacity": 1.0, "visible": false, "locked": true,
        })
    };
    let canvases: Vec<Value> = picture.into_iter().map(canvas).collect();
    json!({
        "format": FORMAT, "name": "", "units": "mm", "params": params, "next_id": FIRST + made.features.len() as u64,
        "features": made.features, "canvases": canvases, "reserved_body_names": [built.body],
    })
}
