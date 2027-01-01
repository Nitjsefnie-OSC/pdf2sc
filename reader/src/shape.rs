//! The small filled paths of a page, whole and with all their outlines, and what each of them left on the page: a letter that is drawn
//! is one (#492). Lines and arrow heads are small filled paths too, and who reads the letters tells them apart.
//! Provenance: original code.

use crate::Page;
use crate::shapes::{Point, Run};
use crate::sight::Sight;
use hayro_interpret::{DrawMode, DrawProps, FillRule};
use std::collections::HashSet;
use std::ops::Range;

/// Points: no letter of a size is larger, as in shapes.rs.
const LARGEST: f64 = 30.0;
/// With more of them, or with more corners in all, the page is a picture that is made of shapes, and none is kept.
const MOST: usize = 8000;
const MOST_POINTS: usize = 500_000;

/// One of them.
pub(crate) struct Shape {
    pub rings: Vec<Vec<Point>>,
    /// The rule that says what is inside of its outlines.
    pub is_even_odd: bool,
    /// Radians: how the units that it was drawn in are turned on the page. A program that puts each letter by a matrix turns them so.
    pub turned: f64,
    /// It is drawn with a pen around it too.
    is_outlined: bool,
    lines: Range<usize>,
    fills: Range<usize>,
    blots: Range<usize>,
    arcs: Range<usize>,
}

impl Shape {
    /// Left, top, right, bottom.
    pub fn area(&self) -> [f64; 4] {
        area_of(self.rings.iter().flatten())
    }
}

pub(crate) fn area_of<'a>(points: impl Iterator<Item = &'a Point>) -> [f64; 4] {
    let none = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    points.fold(none, |a, p| {
        [
            a[0].min(p[0]),
            a[1].min(p[1]),
            a[2].max(p[0]),
            a[3].max(p[1]),
        ]
    })
}

#[derive(Default)]
pub(crate) struct Shapes {
    pub all: Vec<Shape>,
    points: usize,
    /// There were too many.
    full: bool,
}

impl Page {
    /// The path as such a shape, before it is drawn. None: it is too large for a letter, covers nothing, or is not seen for sure.
    pub(crate) fn shape_of(
        &mut self,
        runs: &[Run],
        props: &DrawProps<'_>,
        mode: &DrawMode,
    ) -> Option<Shape> {
        if self.shapes.full || runs.is_empty() || self.sight(props) != Sight::Seen {
            return None;
        }
        let [x0, y0, x1, y1] = area_of(runs.iter().flat_map(|r| &r.points));
        let clip = self.clip();
        let is_in = x0 >= clip.x0 && y0 >= clip.y0 && x1 <= clip.x1 && y1 <= clip.y1;
        let (wide, high) = (x1 - x0, y1 - y0);
        // What is as small as a dot of dust, such as the blank of some programs, is no ink.
        if !is_in || wide.max(high) > LARGEST || wide.max(high) < 0.05 {
            return None;
        }
        let (rule, is_outlined) = match mode {
            DrawMode::Fill(rule) => (rule, false),
            DrawMode::FillAndStroke(rule, _) => (rule, true),
            _ => return None,
        };
        if is_outlined {
            // Its own outline begins behind what was drawn before.
            self.flush();
        }
        let [a, b, ..] = props.transform.as_coeffs();
        Some(Shape {
            rings: runs.iter().map(|r| r.points.clone()).collect(),
            is_even_odd: matches!(rule, FillRule::EvenOdd),
            turned: b.atan2(a),
            is_outlined,
            lines: self.lines.len()..0,
            fills: self.fills.len()..0,
            blots: self.blots.len()..0,
            arcs: self.arcs.len()..0,
        })
    }

    /// Keeps the shape, now that it is drawn.
    pub(crate) fn keep(&mut self, shape: Option<Shape>) {
        let Some(mut shape) = shape else { return };
        if shape.is_outlined {
            self.flush();
        }
        shape.lines.end = self.lines.len();
        shape.fills.end = self.fills.len();
        shape.blots.end = self.blots.len();
        shape.arcs.end = self.arcs.len();
        self.shapes.points += shape.rings.iter().map(Vec::len).sum::<usize>();
        self.shapes.all.push(shape);
        if self.shapes.all.len() > MOST || self.shapes.points > MOST_POINTS {
            self.shapes.all = Vec::new();
            self.shapes.full = true;
        }
    }

    /// Takes the ink of these shapes off the page: it was read. `areas`: the boxes of the rows that it stood in.
    pub(crate) fn without(&mut self, read: &[&Shape], areas: &[[f64; 4]]) {
        let gone = |of: fn(&Shape) -> &Range<usize>| -> HashSet<usize> {
            read.iter().flat_map(|s| of(s).clone()).collect()
        };
        kept(&mut self.lines, &gone(|s| &s.lines));
        kept(&mut self.fills, &gone(|s| &s.fills));
        kept(&mut self.arcs, &gone(|s| &s.arcs));
        let blots = gone(|s| &s.blots);
        kept(&mut self.blots, &blots);
        kept(&mut self.blot_shapes, &blots);
        // Boxes that go on in each other are one by now (opaque.rs).
        let is_read = |b: &[f64; 4]| {
            let slip = 0.1;
            areas
                .iter()
                .any(|a| (0..2).all(|k| b[k] >= a[k] - slip && b[k + 2] <= a[k + 2] + slip))
        };
        self.opaque.0.retain(|b| !is_read(b));
    }
}

/// Without the things at these places.
fn kept<T>(all: &mut Vec<T>, gone: &HashSet<usize>) {
    if gone.is_empty() {
        return;
    }
    let mut at = 0;
    all.retain(|_| {
        at += 1;
        !gone.contains(&(at - 1))
    });
}
