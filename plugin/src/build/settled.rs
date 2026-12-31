//! What the lines of a sheet are is known by distances on the paper: how wide the gap between two dashes is, how flat a stroke of a round,
//! how long the head of an arrow, how high a letter. So all of that is settled at the size of the sheet, also when the sheet is looked at
//! larger for its small sides (#78, small_sides.rs): only then the lines are made larger, each as what it is.
//! Provenance: original code. Which limits these are stands in docs/decisions/78-nothing-left-out.md.

use super::Given;
use super::by_kind::groups;
use super::drawn_holes::with_holes;
use super::given::Turn;
use super::letters::without_letters;
use super::one_width::{Widths, loosen, split};
use super::page::{Bounds, Group};
use crate::file::{File, LineKind};

/// The same lines on a page that is so many times as large.
pub fn times(kinds: &[LineKind], by: f64) -> Vec<LineKind> {
    let mut out = kinds.to_vec();
    for kind in &mut out {
        for l in &mut kind.lines {
            *l = l.map(|v| v * by);
        }
        for c in &mut kind.arcs {
            *c = [c[0] * by, c[1] * by, c[2] * by, c[3], c[4]];
        }
    }
    out
}

impl Group {
    pub fn grow(&mut self, by: f64) {
        for (a, b) in &mut self.lines {
            (*a, *b) = (a.map(|v| v * by), b.map(|v| v * by));
        }
        for c in &mut self.arcs {
            (c.centre, c.radius) = (c.centre.map(|v| v * by), c.radius * by);
        }
        self.threads.iter_mut().for_each(|wide| *wide *= by);
    }
}

/// The lines of the page by their kind, each hidden line and each round in one piece, without letters and without the lines of the sizes;
/// what their widths say, and whether a shape was too full to look for holes in it (drawn_holes.rs). `sizes` and `page` are as large as
/// the page is looked at.
pub fn settled(
    file: &File,
    turn: &Turn,
    sizes: &[Given],
    page: Bounds,
) -> (Vec<Group>, Widths, bool) {
    let by = file.drawing.larger.unwrap_or(1.0);
    let mut groups = groups(&file.drawing, turn);
    groups.iter_mut().for_each(|g| g.grow(1.0 / by));
    let on_paper = |s: &Given| Given {
        points: s.points.iter().map(|p| p.map(|v| v / by)).collect(),
        ..s.clone()
    };
    let sizes: Vec<Given> = sizes.iter().map(on_paper).collect();
    let page = page.map(|v| v / by);
    if file.by_color {
        loosen(&mut groups);
    }
    // A picture has the outline alone, and its sizes stand at the edges themselves.
    let widths = if file.drawing.is_picture() {
        Widths::Differ
    } else {
        split(&mut groups, &sizes, page)
    };
    let is_passed = with_holes(&mut groups, &sizes, page);
    without_letters(&mut groups, &sizes);
    groups.iter_mut().for_each(|g| g.grow(by));
    (groups, widths, is_passed)
}
