//! What was read from the page as a file of dimensions (docs/format.md), which is what the builder starts from. A size that
//! is not sure keeps its likelier value, and why it is not sure; what cannot be used is named.
//! Provenance: port of `propose` in `web/page/proposals.js`, of this repository.

use crate::sheet::{far, general, known, lines, projection, title};
use pdf2sc_plugin::file::{self, File};
use pdf2sc_plugin::{MAX_ROWS, number, short};
use pdf2sc_reader::Page;
use pdf2sc_reader::sizes::{About, Kind, Note, Size, Sizes, State, Unit};
use serde_json::{Value, json};
use std::collections::BTreeMap;

const READER: &str = "pdf2sc reader";

/// Which drawing it is.
pub struct Source<'a> {
    pub name: &'a str,
    pub sha256: &'a str,
    /// How many pages the file has. The first one is read.
    pub pages: usize,
}

pub struct Read {
    pub file: File,
    /// Why a size is not sure, by its number in the file.
    pub doubts: BTreeMap<usize, Vec<String>>,
    /// The sizes that no part can go by, in words.
    pub unused: Vec<String>,
    /// What is not sure about the whole drawing.
    pub about: Vec<String>,
}

/// How long the line of a size is on the part, by the scale: what its number should be.
fn measured(size: &Size, per_point: f64) -> Option<f64> {
    let long = match (size.kind, size.points.as_slice()) {
        (Kind::Length, &[a, b]) => far([a, b]),
        (Kind::Diameter | Kind::Radius, &[a, b, c]) => {
            // The circle through three points: the product of the sides by four times the area.
            let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            let r = far([a, b]) * far([b, c]) * far([c, a]) / (2.0 * area.abs());
            if size.kind == Kind::Radius {
                r
            } else {
                2.0 * r
            }
        }
        _ => return None,
    };
    Some(long * per_point).filter(|l| l.is_finite() && *l > 0.0)
}

/// The text and the value of a size: of one that can be read in more ways, the way that fits its line.
fn likelier(size: &Size, per_point: Option<f64>) -> Option<(String, f64)> {
    if let Some(value) = size.value {
        return Some((size.text.clone(), value));
    }
    let long = measured(size, per_point?)?;
    let sign = match size.kind {
        Kind::Diameter => "Ø",
        Kind::Radius => "R",
        _ => "",
    };
    let bare = |t: &String| t.trim_start_matches(['Ø', '⌀', 'R', ' ']).to_string();
    let all = size.others.iter().map(bare);
    let read = all.filter_map(|t| Some((number::decimal_of(&t)?, t)));
    read.map(|(value, t)| ((value - long).abs() / long, value, t))
        .filter(|(off, ..)| *off < 0.01)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, value, t)| (format!("{sign}{t}"), value))
}

fn words(size: &Size) -> Option<String> {
    let reference = size.reference.then(|| "for reference".to_string());
    let all = reference.into_iter().chain(size.words.iter().cloned());
    let all: Vec<String> = all.collect();
    Some(short(&all.join(", "), 200)).filter(|w| !w.is_empty())
}

struct List {
    all: Vec<Value>,
    doubts: BTreeMap<usize, Vec<String>>,
    unused: Vec<String>,
    unit: &'static str,
    page: [f64; 2],
}

impl List {
    fn add(&mut self, kind: &str, more: &Value, doubts: Vec<String>) {
        let n = self.all.len();
        let mut one = json!({
            "id": format!("d{}", n + 1), "key": format!("{:016x}", n + 1), "kind": kind, "about": null, "name": null,
            "text": null, "words": null, "belongs_to": null, "value": null, "unit": null, "tolerance": null, "count": 1,
            "points": [], "view": null, "read_by": {"who": "reader", "name": READER}, "confidence": null,
            "doubtful": !doubts.is_empty(), "other_readings": [], "corrected_from": null,
            // Nobody has looked yet. The importer builds all the same, and the report says so (docs/decisions/168-pdf-to-part.md).
            "confirmed": true,
        });
        for (key, value) in more.as_object().into_iter().flatten() {
            one[key] = value.clone();
        }
        self.all.push(one);
        if !doubts.is_empty() {
            self.doubts.insert(n, doubts);
        }
    }

    fn on_page(&self, p: &[f64; 2]) -> bool {
        (0..2).all(|k| (0.0..=self.page[k]).contains(&p[k]))
    }

    /// The part is built without a size that cannot be used, when no place of it needs one. It is always said.
    fn unusable(&mut self, size: &Size, why: &str) {
        let text = short(&size.text, 80);
        self.unused.push(format!("\"{text}\", {why}"));
    }

    fn size(&mut self, size: &Size, per_point: Option<f64>) {
        let placed = !size.points.is_empty() && size.points.iter().all(|p| self.on_page(p));
        let kind = match size.kind {
            Kind::Length => "length",
            Kind::Diameter => "diameter",
            Kind::Radius => "radius",
            Kind::Angle => return self.unusable(size, "an angle"),
        };
        let Some((read, value)) = likelier(size, per_point) else {
            return self.unusable(size, "which cannot be read for sure");
        };
        if !placed && size.kind == Kind::Length {
            return self.unusable(size, "whose line was not found");
        }
        let mut doubts: Vec<String> = size.doubts.iter().map(ToString::to_string).collect();
        if size.value.is_none() {
            doubts.insert(0, format!("{read} was taken because it fits its line."));
        } else if size.fits == Some(false) && doubts.is_empty() {
            doubts.push("The number does not fit the length of its line.".into());
        }
        let others: Vec<String> = size.others.iter().map(|o| short(o, 80)).collect();
        let others: Vec<&String> = others.iter().filter(|o| !o.is_empty()).take(5).collect();
        if !others.is_empty() {
            let all: Vec<&str> = others.iter().map(|o| o.as_str()).collect();
            doubts.push(format!("It can also be read as {}.", all.join(" or ")));
        }
        let tolerance = size
            .tolerance
            .map(|t| json!({"upper": t.upper, "lower": t.lower}));
        let points = if placed { size.points.as_slice() } else { &[] };
        let mut more = json!({
            "text": short(&read, 500), "words": words(size), "value": value, "unit": self.unit, "tolerance": tolerance,
            "count": size.count, "points": points, "other_readings": others,
        });
        if size.reference || size.basic {
            more["role"] = json!(if size.reference { "reference" } else { "basic" });
        }
        self.add(kind, &more, doubts);
    }

    /// `holes`: where the text of each round stands, and its number.
    fn note(&mut self, note: &Note, holes: &[([f64; 2], usize)]) {
        let about = match note.about {
            About::Thread => "thread",
            About::Depth => "depth",
            About::Other => "other",
        };
        // "Ø9 x 12 DEEP" is a hole and a note at one place.
        let mine = |h: &&([f64; 2], usize)| about == "depth" && far([h.0, note.at]) < 0.01;
        let mine: Vec<usize> = holes.iter().filter(mine).map(|h| h.1).collect();
        let whose = match mine.as_slice() {
            [one] => Some(format!("d{}", one + 1)),
            _ => None,
        };
        let points: Vec<[f64; 2]> = [note.at].into_iter().filter(|p| self.on_page(p)).collect();
        let more = json!({
            "about": about, "text": short(&note.text, 500), "belongs_to": whose, "count": note.count, "points": points,
        });
        let doubts = note.doubts.iter().map(ToString::to_string).collect();
        self.add("note", &more, doubts);
    }
}

/// The unit, and what to say about it when the drawing does not name it.
fn unit(sizes: &Sizes) -> Result<(Unit, Option<String>), String> {
    if let Some(unit) = sizes.foreign {
        return Err(format!("it is in {unit}, and only mm and inches are read"));
    }
    match (sizes.unit, sizes.scale.unit) {
        (Some(unit), _) => Ok((unit, None)),
        (None, Some(unit)) => Ok((
            unit,
            Some(format!(
                "The drawing does not name its unit. It was taken as {unit}: only that fits its scale and its lines."
            )),
        )),
        _ if sizes.units.len() > 1 => Err("it names more than one unit".into()),
        _ => Err("it does not say whether it is in mm or in inches".into()),
    }
}

/// The sizes of the page as a file, or in one line what of the whole drawing is missing.
pub fn read(page: &Page, sizes: &Sizes, source: &Source) -> Result<Read, String> {
    if sizes.sizes.is_empty() {
        return Err("no size was found on it".into());
    }
    let (unit, told) = unit(sizes)?;
    let from = if told.is_none() { "drawing" } else { "default" };
    let mut about = Vec::from_iter(told);
    let scale = &sizes.scale;
    if scale.state == State::Differ {
        about.push(format!(
            "The scale {} in the title block is not the one of the lines. The part has the numbers of the sizes.",
            scale.said.as_deref().unwrap_or_default()
        ));
    }
    let per_point = scale.per_point.or(scale.per_words).filter(|p| *p > 0.0);
    let mut list = List {
        all: Vec::new(),
        doubts: BTreeMap::new(),
        unused: Vec::new(),
        unit: match unit {
            Unit::Mm => "mm",
            Unit::Inch => "inch",
        },
        page: [page.width, page.height],
    };
    let mut holes = Vec::new();
    for size in &sizes.sizes {
        let before = list.all.len();
        list.size(size, per_point);
        let round = matches!(size.kind, Kind::Diameter | Kind::Radius);
        if round && list.all.len() > before {
            holes.push((size.at, before));
        }
    }
    for note in &sizes.notes {
        list.note(note, &holes);
    }
    let known = per_point.map(|p| known(&list.all, p, page));
    let name = Some(short(source.name, 200)).filter(|n| !n.is_empty());
    let mut drawing = json!({
        "sha256": source.sha256, "file_name": name, "kind": "pdf", "turn": 0, "unit": list.unit, "unit_from": from,
        "page": {"number": 1, "of": source.pages.clamp(1, 10_000), "width": page.width, "height": page.height, "unit": "pt"},
        "scale": known, "projection": projection(page), "lines": lines(page),
        "title_block": title(&sizes.title, scale.said.as_ref()), "views": [],
    });
    if let Some(general) = general(sizes) {
        drawing["general_tolerance"] = general;
    }
    let file = json!({
        "format": "pdf2sc-dimensions", "version": 2, "drawing": drawing, "dimensions": list.all,
    });
    // The words of a refusal there are for a person who has such a file.
    let file = file::read(file.to_string().as_bytes()).map_err(|_| {
        let many = list.all.len() > MAX_ROWS;
        let why = if many {
            "it has more sizes than a part can be built from"
        } else {
            "its sizes contradict each other"
        };
        String::from(why)
    })?;
    Ok(Read {
        file,
        doubts: list.doubts,
        unused: list.unused,
        about,
    })
}
