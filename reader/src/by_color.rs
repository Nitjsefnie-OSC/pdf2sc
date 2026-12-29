//! A sheet that draws all of its lines in one width, and tells them apart by color (#188): the lines of its sizes have one that
//! the edges do not have. They get a thinner pen here, as other sheets draw them, so that every rule about widths holds.
//! Provenance: original code.

use crate::Page;
use crate::pen::{Color, Pen};
use crate::shapes::{Point, distance};
use crate::sizes::{Kind, Sizes};
use std::collections::{BTreeMap, BTreeSet};

/// So many sizes say which color their lines have, and at most a quarter as many another one.
const ENOUGH: usize = 3;
const OTHERS: usize = 4;
/// So many lines have another color: the edges.
const EDGES: usize = 3;
/// Points: how far a dimension line lies beside the marks of its size, and how far it goes on behind them.
const BESIDE: f64 = 0.6;
const BEHIND: f64 = 30.0;
/// Shorter ones are pieces of arrows and signs.
const SHORT: f64 = 3.0;

/// Of 255, in red, green and blue: a line as pale as this is one to write on, or a grid.
const PALE: u8 = 200;

/// How a thin line is to an edge.
const THIN: f64 = 0.5;

fn lies_on([p, q]: [Point; 2], a: Point, b: Point) -> bool {
    let long = distance(a, b);
    if long < SHORT || distance(p, q) < SHORT {
        return false;
    }
    let u = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
    [p, q].iter().all(|c| {
        let d = [c[0] - a[0], c[1] - a[1]];
        let (along, beside) = (d[0] * u[0] + d[1] * u[1], d[0] * u[1] - d[1] * u[0]);
        beside.abs() < BESIDE && (-BEHIND..=long + BEHIND).contains(&along)
    })
}

impl Page {
    fn pens(&self) -> impl Iterator<Item = &Pen> {
        let lines = self.lines.iter().filter_map(|(_, pen)| pen.as_ref());
        lines.chain(self.arcs.iter().map(|(_, pen)| pen))
    }

    /// Are all whole lines equally wide?
    fn has_one_width(&self) -> bool {
        let mut whole = self.pens().filter(|p| p.dash == "none");
        let first = whole.next().map(|p| p.width);
        first.is_some_and(|width| whole.all(|p| p.width == width))
    }

    /// The color of the lines at which the sizes stand, when nearly all of them have the same one.
    fn color_of_sizes(&self, sizes: &Sizes) -> Option<Color> {
        let mut votes: BTreeMap<Color, usize> = BTreeMap::new();
        for size in sizes.sizes.iter().filter(|s| s.kind == Kind::Length) {
            let [a, b] = size.points[..] else { continue };
            let its = self.lines.iter().filter_map(|(line, pen)| {
                let pen = pen.as_ref().filter(|p| p.dash == "none")?;
                lies_on(*line, a, b).then_some(pen.color?)
            });
            for color in its.collect::<BTreeSet<Color>>() {
                *votes.entry(color).or_default() += 1;
            }
        }
        let (color, most) = votes.iter().max_by_key(|v| v.1)?;
        let others: usize = votes.iter().filter(|v| v.0 != color).map(|v| v.1).sum();
        (*most >= ENOUGH && others * OTHERS <= *most).then_some(*color)
    }

    /// Makes the lines of the sizes thinner than the edges when only the color tells them apart, and the dashed lines too.
    pub fn thin_by_color(&mut self, sizes: &Sizes) {
        if !self.has_one_width() {
            return;
        }
        let Some(color) = self.color_of_sizes(sizes) else {
            return;
        };
        let is_edge = |p: &&Pen| p.dash == "none" && p.color.is_some_and(|c| c != color);
        if self.pens().filter(is_edge).count() < EDGES {
            return;
        }
        let lines = self.lines.iter_mut().filter_map(|(_, pen)| pen.as_mut());
        for pen in lines.chain(self.arcs.iter_mut().map(|(_, pen)| pen)) {
            let is_pale = pen.color.is_some_and(|c| c.iter().all(|n| *n >= PALE));
            if pen.dash != "none" || pen.color == Some(color) || is_pale {
                pen.width *= THIN;
            }
        }
    }
}
