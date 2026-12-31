//! Makes a page of what was found on a picture, as the rules for the sizes know it from a PDF: in points, with letters as high as the
//! rules expect them.
//! Provenance: original code; the size of the letters is that of `web/page/scan.js`, of this repository.

use super::arrows::Arrow;
use super::dots::Dot;
use super::fit::{Circle, minus};
use super::lines::Bow;
use super::pens::{Drawn, Pens};
use super::text::Said;
use crate::pen::Pen;
use crate::shapes::{Arc, Point, distance};
use crate::{Page, Text};
use std::f64::consts::TAU;

/// Points: the letters of a drawing are about this large, with the part of it that a capital is high.
const EM: f64 = 9.0;
const CAPITAL: f64 = 0.72;

/// A sign of a text that is not sure, where it stands, and what else it can be.
#[derive(Clone, Debug, PartialEq)]
pub struct Doubtful {
    pub at: Point,
    pub sign: char,
    pub other: Option<char>,
    /// It does not stand in the text: there is room for it, and it can be lost.
    pub lost: bool,
    /// Only the second reader saw the number that it is in (second.rs).
    pub second: bool,
}

impl Doubtful {
    /// Can it change a number? A letter that can only be another letter cannot.
    pub fn is_of_number(&self) -> bool {
        !self.sign.is_alphabetic() || self.other.is_some_and(|o| !o.is_alphabetic())
    }
}

/// All that was found on a picture, in its own pixels.
pub struct Trace {
    pub size: [usize; 2],
    /// How high a capital is.
    pub cap: f64,
    pub lines: Vec<Drawn>,
    pub bows: Vec<Bow>,
    pub arrows: Vec<Arrow>,
    /// Small filled rounds on the lines: a dimension line can end in one.
    pub dots: Vec<Dot>,
    /// The ends of dimension lines that have no arrows.
    pub bare: Vec<[Point; 2]>,
    pub said: Vec<Said>,
    /// Those outside of the frame of a crowded sheet.
    pub outside: Vec<Said>,
    pub pens: Pens,
    /// The boxes of shaded pictures of the part.
    pub shaded: Vec<[usize; 4]>,
    /// So many short pieces of lines were left out, as the sheet has too many.
    pub left: usize,
    /// The boxes of what is as large as letters, and that nobody read.
    pub unread: Vec<[f64; 4]>,
}

/// The part of a line that lies in a row of letters is a stroke of one: an underline does not go through them. A row that took no ink
/// (second.rs) has no strokes: what lies in it stays a line.
fn in_word(l: &Drawn, said: &[Said]) -> bool {
    said.iter().filter(|w| !w.ids.is_empty()).any(|w| {
        let [a, b] = w.way.map(|n| n as f64);
        let inside = |p: &Point| {
            let [x, y] = minus(*p, w.at);
            let (u, v) = (a * x + b * y, b * x - a * y);
            u > 0.0 && u < w.long && v > 0.12 * w.cap && v < 0.95 * w.cap
        };
        distance(l.ends[0], l.ends[1]) < w.cap && l.ends.iter().all(inside)
    })
}

impl Trace {
    /// How many points a pixel is.
    fn scale(&self) -> f64 {
        EM * CAPITAL / self.cap
    }

    pub fn page(&self) -> Page {
        let q = self.scale();
        let to = |p: Point| p.map(|v| (v + 0.5) * q);
        let [w, h] = self.size.map(|n| n as f64 * q);
        let mut page = Page::new(w, h, false);
        let pen = |width: f64, dash| Pen {
            width: (width * q * 100.0).round() / 100.0,
            dash,
            // A picture is read in grey.
            color: None,
        };
        let lines = self.lines.iter().filter(|l| !in_word(l, &self.said));
        page.lines = lines
            .map(|l| (l.ends.map(to), Some(pen(l.width, l.dash))))
            .collect();
        page.arcs = self
            .bows
            .iter()
            .map(|b| {
                let Circle { centre, radius } = b.circle;
                let arc = Arc {
                    centre: to(centre),
                    radius: radius * q,
                    from: b.from.rem_euclid(TAU),
                    sweep: b.sweep,
                    off: 0.0,
                };
                (arc, pen(self.pens.width(b.weight), "none"))
            })
            .collect();
        page.fills = self
            .arrows
            .iter()
            .map(|a| a.corners().into_iter().map(to).collect())
            .collect();
        // A dot is a round of twelve corners, as a program draws it.
        page.fills.extend(self.dots.iter().map(|d| {
            let corner = |k: usize| {
                let a = TAU * k as f64 / 12.0;
                let (x, y) = (a.cos() * d.wide / 2.0, a.sin() * d.wide / 2.0);
                to([d.centre[0] + x, d.centre[1] + y])
            };
            (0..12).map(corner).collect()
        }));
        let text = |s: &Said| Text {
            text: s.text.clone(),
            at: to(s.at),
            along: s.way.map(|n| n as f64),
            width: s.long * q,
            by_shape: Vec::new(),
            height: s.cap * q / CAPITAL,
            unsure: false,
            parts: Vec::new(),
            unclear: (s.unsure.iter())
                .map(|d| Doubtful {
                    at: to(d.at),
                    ..d.clone()
                })
                .collect(),
        };
        page.texts.extend(self.said.iter().map(text));
        page.outside = self.outside.iter().map(text).collect();
        page.scanned = true;
        page.bare = self.bare.iter().map(|ends| ends.map(to)).collect();
        page.opaque.add(self.shaded.iter().map(|b| {
            let [x0, y0, x1, y1] = b.map(|v| v as f64);
            let (a, b) = (to([x0 - 0.5, y0 - 0.5]), to([x1 + 0.5, y1 + 0.5]));
            [a[0], a[1], b[0], b[1]]
        }));
        page.images = self.shaded.len();
        page.lines_left = self.left;
        let weighed = self.arrows.iter().filter(|a| a.weighed);
        page.faint_heads = weighed.map(|a| to(a.tip)).collect();
        let boxes = self.unread.iter().map(|[x0, y0, x1, y1]| {
            let (a, b) = (to([x0 - 0.5, y0 - 0.5]), to([x1 - 0.5, y1 - 0.5]));
            [a[0], a[1], b[0], b[1]]
        });
        page.unread = boxes.collect();
        page
    }
}
