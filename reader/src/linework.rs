//! The lines and arcs of a page apart by their kind (width; whole, dashed or a chain), as the file of dimensions takes them.
//! Provenance: port of `linework` in `web/page/linework.js`, of this repository.

use crate::Page;

/// As many as docs/format.md allows.
const MOST_KINDS: usize = 20;
const MOST_LINES: usize = 8000;

#[derive(Clone, Debug, PartialEq)]
pub struct LineKind {
    pub width: f64,
    /// "none", "dash" or "chain".
    pub dash: &'static str,
    /// Both ends of each line: x, y, x, y.
    pub lines: Vec<[f64; 4]>,
    /// Centre, radius, where it begins and how far it goes on, in radians.
    pub arcs: Vec<[f64; 5]>,
}

fn round(n: f64, digits: i32) -> f64 {
    let by = 10_f64.powi(digits);
    // + 0.0: no minus before a zero.
    (n * by).round() / by + 0.0
}

fn kind<'a>(all: &'a mut Vec<LineKind>, width: f64, dash: &'static str) -> &'a mut LineKind {
    let is = |k: &LineKind| k.width == width && k.dash == dash;
    let i = all.iter().position(is).unwrap_or_else(|| {
        all.push(LineKind {
            width,
            dash,
            lines: Vec::new(),
            arcs: Vec::new(),
        });
        all.len() - 1
    });
    &mut all[i]
}

impl Page {
    /// All of them, the widest kind first.
    pub fn line_kinds(&self) -> Vec<LineKind> {
        let mut all = Vec::new();
        for ([a, b], pen) in &self.lines {
            // A line without a pen was drawn as a thin filled box.
            let (width, dash) = pen.as_ref().map_or((0.0, "none"), |p| (p.width, p.dash));
            let line = [a[0], a[1], b[0], b[1]].map(|n| round(n, 3));
            kind(&mut all, width, dash).lines.push(line);
        }
        for (arc, pen) in &self.arcs {
            let [x, y, r] = [arc.centre[0], arc.centre[1], arc.radius].map(|n| round(n, 3));
            let [from, sweep] = [arc.from, arc.sweep].map(|n| round(n, 5));
            let arc = [x, y, r, from, sweep];
            kind(&mut all, pen.width, pen.dash).arcs.push(arc);
        }
        all.sort_by(|a, b| b.width.total_cmp(&a.width));
        all
    }

    /// The same; none when a file cannot hold them all: some alone would be another drawing.
    pub fn linework(&self) -> Option<Vec<LineKind>> {
        let all = self.line_kinds();
        let fits = all.len() <= MOST_KINDS && self.lines.len() + self.arcs.len() <= MOST_LINES;
        fits.then_some(all)
    }
}
