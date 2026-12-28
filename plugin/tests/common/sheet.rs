//! A made-up drawing from its lines and sizes, in points of the page.
//! Provenance: original code.

use super::{draw, plate_with_lines, set, size};
use serde_json::{Value, json};

pub type P = [f64; 2];
pub type L = [f64; 4];

/// One size: kind, value, marks, what stands beside it, how many times.
#[derive(Clone)]
pub struct Said {
    pub kind: &'static str,
    pub value: f64,
    pub points: Vec<P>,
    pub words: Option<&'static str>,
    pub count: u32,
}

fn length(value: f64, points: Vec<P>) -> Said {
    Said {
        kind: "length",
        value,
        points,
        words: None,
        count: 1,
    }
}

/// A length along the paper's x, its line at this height.
pub fn across(value: f64, x0: f64, x1: f64, y: f64) -> Said {
    length(value, vec![[x0, y], [x1, y]])
}

pub fn down(value: f64, y0: f64, y1: f64, x: f64) -> Said {
    length(value, vec![[x, y0], [x, y1]])
}

/// A diameter or a radius, marked at three places of its round; `r` in points.
pub fn round(kind: &'static str, value: f64, c: P, r: f64, at: [f64; 3]) -> Said {
    let points = at.map(|a: f64| [c[0] + r * a.cos(), c[1] + r * a.sin()]);
    Said {
        kind,
        points: points.to_vec(),
        ..length(value, Vec::new())
    }
}

impl Said {
    pub fn words(mut self, words: &'static str) -> Self {
        self.words = Some(words);
        self
    }

    pub fn times(mut self, count: u32) -> Self {
        self.count = count;
        self
    }
}

pub fn box_of(x0: f64, y0: f64, x1: f64, y1: f64) -> [L; 4] {
    [
        [x0, y0, x1, y0],
        [x1, y0, x1, y1],
        [x1, y1, x0, y1],
        [x0, y1, x0, y0],
    ]
}

/// The first size gives the scale.
#[derive(Default, Clone)]
pub struct Drawing {
    pub solid: Vec<L>,
    pub arcs: Vec<[f64; 5]>,
    pub dashed: Vec<L>,
    pub dashed_arcs: Vec<[f64; 5]>,
    pub chain: Vec<L>,
    pub thin: Vec<L>,
    pub sizes: Vec<Said>,
    /// What a note says, and what it is about.
    pub notes: Vec<(&'static str, &'static str, P)>,
}

impl Drawing {
    pub fn new() -> Self {
        Drawing::default()
    }

    pub fn file(&self) -> Value {
        let mut file = plate_with_lines();
        let first = &self.sizes[0];
        file["drawing"]["lines"] = json!([]);
        file["drawing"]["scale"] = json!({"from": first.points[0], "to": first.points[1],
            "distance": first.value, "text": first.value.to_string()});
        file["drawing"]["title_block"]["scale"] = json!(null);
        file["dimensions"] = json!([]);
        draw(&mut file, 1.4, "none", &self.solid, &self.arcs);
        if !self.dashed.is_empty() || !self.dashed_arcs.is_empty() {
            draw(&mut file, 0.7, "dash", &self.dashed, &self.dashed_arcs);
        }
        if !self.chain.is_empty() {
            draw(&mut file, 0.5, "chain", &self.chain, &[]);
        }
        if !self.thin.is_empty() {
            draw(&mut file, 0.5, "none", &self.thin, &[]);
        }
        for s in &self.sizes {
            let n = size(&mut file, s.kind, s.value, &s.points, s.words);
            let mut more = json!({"count": s.count});
            if s.kind == "angle" {
                more["unit"] = json!("degree");
            }
            set(&mut file["dimensions"][n], more);
        }
        for (text, about, at) in &self.notes {
            let n = size(&mut file, "note", 0.0, &[*at], None);
            let more = json!({"text": text, "about": about, "value": null, "unit": null, "tolerance": null});
            set(&mut file["dimensions"][n], more);
        }
        file
    }
}

/// A pin of 30 x 40 mm with a chamfer of 2 mm at its right end, 3 points for a mm.
pub fn pin(note: Option<&'static str>) -> Drawing {
    let m = 210.0;
    let mut d = Drawing::new();
    d.solid.extend([
        [100.0, m - 45.0, 214.0, m - 45.0],
        [214.0, m - 45.0, 220.0, m - 39.0],
        [220.0, m - 39.0, 220.0, m + 39.0],
        [220.0, m + 39.0, 214.0, m + 45.0],
        [214.0, m + 45.0, 100.0, m + 45.0],
        [100.0, m + 45.0, 100.0, m - 45.0],
        [214.0, m - 45.0, 214.0, m + 45.0],
    ]);
    d.arcs
        .extend([45.0, 39.0].map(|r| [440.0, m, r, 0.0, std::f64::consts::TAU]));
    d.sizes.push(across(40.0, 100.0, 220.0, 300.0));
    d.sizes
        .push(round("diameter", 30.0, [90.0, m], 45.0, [0.3, 2.4, 4.5]));
    let at = [217.0, m - 42.0];
    d.notes.extend(note.map(|text| (text, "other", at)));
    d
}

/// A plate of 100 x 60 with a hole of 10, 4 points for a mm, and no other view: nothing says how thick it is, nor where the
/// hole is. `x`: its middle on the page, 300 for the middle of the plate.
pub fn one_view(x: f64) -> Value {
    let mut file = super::sheet();
    let outline = super::rectangle(100.0, 100.0, 500.0, 340.0);
    let hole = [x, 220.0, 20.0, 0.0, 360.0];
    draw(&mut file, 1.4, "none", &outline, &[hole]);
    let middle = [[x - 26.0, 220.0, x + 26.0, 220.0]];
    draw(&mut file, 0.5, "chain", &middle, &[]);
    let wide = [[100.0, 380.0], [500.0, 380.0]];
    size(&mut file, "length", 100.0, &wide, None);
    let high = [[60.0, 100.0], [60.0, 340.0]];
    size(&mut file, "length", 60.0, &high, None);
    let round = [[x + 20.0, 220.0], [x, 240.0], [x - 20.0, 220.0]];
    size(&mut file, "diameter", 10.0, &round, None);
    file
}

/// A ring of 60 x 8 mm with a bore of 40 mm, 3 points for a mm. The sheet has no hidden lines, and both diameters have their
/// dimension lines beside the view of the end: one above it, one at its right. `words`: what stands beside the bore.
pub fn ring(words: Option<&'static str>) -> Drawing {
    let (middle, at) = ([440.0, 210.0], [0.3, 2.4, 4.5]);
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 120.0, 124.0, 300.0));
    let whole = std::f64::consts::TAU;
    d.arcs
        .extend([90.0, 60.0].map(|r| [middle[0], middle[1], r, 0.0, whole]));
    d.sizes.push(across(8.0, 100.0, 124.0, 330.0));
    d.sizes
        .push(round("diameter", 60.0, [middle[0], 100.0], 90.0, at));
    d.sizes.push(Said {
        words,
        ..round("diameter", 40.0, [560.0, middle[1]], 60.0, at)
    });
    d
}
