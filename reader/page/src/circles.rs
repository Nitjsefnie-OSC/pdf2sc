//! Which circles with the number of an inspection (#366) are left out of the lines that the page saves: only those that can be no hole,
//! by the same judgement as in the importer. The file has no row for the others, so they stay, and the builder asks for their size.
//! Provenance: original code; where the views are, `plugin/src/sketches.rs` says.

use crate::sheet;
use pdf2sc_plugin::file::{self, File};
use pdf2sc_plugin::sketches::{Sketches, can_be_hole};
use pdf2sc_reader::Page;
use pdf2sc_reader::shapes::Point;
use pdf2sc_reader::sizes::{About, Kind, Numbered, Sizes};
use serde_json::{Value, json};

/// One size or note, as far as the view finder looks at it: its kind and its places. None: the file would not take its places.
fn size(id: usize, kind: &str, about: Option<&str>, text: &str, points: &[Point]) -> Value {
    json!({
        "id": format!("d{id}"), "kind": kind, "about": about, "name": null, "text": pdf2sc_plugin::short(text, 500), "words": null,
        "belongs_to": null, "value": null, "unit": null, "tolerance": null, "count": 1, "points": points, "view": null,
        "read_by": {"who": "reader", "name": "page"}, "confidence": null, "doubtful": false, "other_readings": [],
        "corrected_from": null, "confirmed": false,
    })
}

/// The page as a file, for the view finder alone. None: it holds more than a file can.
fn file(page: &Page, sizes: &Sizes) -> Option<File> {
    let is_on =
        |p: &Point| (0.0..=page.width).contains(&p[0]) && (0.0..=page.height).contains(&p[1]);
    let fits = |points: &[Point], need: usize| {
        let twice = (1..points.len()).any(|i| points[..i].contains(&points[i]));
        points.len() == need && points.iter().all(is_on) && !twice
    };
    let mut all = Vec::new();
    for s in &sizes.sizes {
        let (kind, need) = match s.kind {
            Kind::Length => ("length", 2),
            Kind::Diameter => ("diameter", 3),
            Kind::Radius => ("radius", 3),
            Kind::Angle => ("angle", 3),
        };
        if fits(&s.points, need) {
            all.push(size(all.len() + 1, kind, None, &s.text, &s.points));
        }
    }
    for n in &sizes.notes {
        let about = match n.about {
            About::Thread => "thread",
            About::Depth => "depth",
            About::Other => "other",
        };
        if fits(&[n.at], 1) {
            all.push(size(all.len() + 1, "note", Some(about), &n.text, &[n.at]));
        }
    }
    let lines = page.linework(sizes.holes.as_ref())?;
    let file = json!({
        "format": "pdf2sc-dimensions", "version": 2, "dimensions": all,
        "drawing": {
            "sha256": "0".repeat(64), "file_name": null, "kind": "pdf", "turn": 0, "unit": null,
            "page": {"number": 1, "of": 1, "width": page.width, "height": page.height, "unit": "pt"},
            "scale": null, "projection": null, "lines": sheet::lines(&lines), "views": [],
            "title_block": {"part_name": null, "drawing_number": null, "revision": null, "material": null, "scale": null},
        },
    });
    file::read(file.to_string().as_bytes()).ok()
}

/// Takes those out of the lines of the page that can be no hole. When nobody can say, all stay.
pub fn leave_out(page: &mut Page, sizes: &Sizes) {
    if sizes.numbered.is_empty() {
        return;
    }
    // The views are looked for as in the importer: without all of these circles, and with the lines that it goes by.
    let whole = (page.lines.clone(), page.arcs.clone());
    page.without_numbers(&sizes.numbered);
    page.thin_by_color(sizes);
    page.without_pictures(sizes);
    let file = file(page, sizes);
    (page.lines, page.arcs) = whole;
    let Some(file) = file else { return };
    let views = Sketches::new(&file, false);
    let is_none = |n: &&Numbered| can_be_hole(views.as_ref(), n.centre, n.outside).is_none();
    page.without_numbers(sizes.numbered.iter().filter(is_none));
}
