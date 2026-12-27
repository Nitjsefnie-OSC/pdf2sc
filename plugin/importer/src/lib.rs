//! The importer of pdf2sc (#166): a PDF drawing that is opened in SolidCraft, or dropped on its window, becomes a new design
//! with the sheet as a picture and its lines as a sketch. No size is used and no part is built yet (#168).
//! Provenance: original code; the interface is SolidCraft's (wit/plugin.wit).

#[cfg(target_arch = "wasm32")]
mod component;
mod design;

use pdf2sc_reader::{Drawing, Page, Refusal};
use serde_json::{Value, json};

/// The new design, as SolidCraft's own file, and the report that SolidCraft shows after it is open.
pub struct Opened {
    pub design: String,
    pub report: Value,
}

pub fn open(bytes: Vec<u8>) -> Result<Opened, Refusal> {
    let drawing = Drawing::open(bytes)?;
    let page = drawing.read(0)?;
    let picture = drawing.paint(0)?;
    Ok(Opened {
        design: design::design(&page, picture.as_ref()).to_string(),
        report: report(&page, drawing.pages(), picture.is_some()),
    })
}

/// SolidCraft opens a box with it after each import: one short line, and more only when something is missing.
fn report(page: &Page, pages: usize, painted: bool) -> Value {
    let what = if pages > 1 {
        format!("Page 1 of {pages}")
    } else {
        "The drawing".into()
    };
    let missing = |code: &str, title: &str, message: &str| json!({"severity": "degraded", "code": code, "title": title, "subject": "", "message": message});
    let mut items = Vec::new();
    if page.font_missing {
        items.push(missing(
            "font",
            "Some texts may be missing",
            "A font of this PDF could not be read. Compare the numbers with the PDF.",
        ));
    }
    if page.unsure > 0 {
        items.push(missing(
            "unsure",
            "Some lines may not be right",
            "The PDF may hide them, or gives them no place on the sheet. Compare the lines with the picture.",
        ));
    }
    if !painted {
        items.push(missing(
            "picture",
            "The picture of the sheet is missing",
            "Only its lines are here.",
        ));
    }
    json!({"summary": format!("{what} is open. No part is built yet."), "items": items})
}
