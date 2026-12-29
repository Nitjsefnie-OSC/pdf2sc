//! Whether a shape on the sheet is sure to be a picture of a part, seen aslant (#103): of a block here, of a round part in ovals.rs
//! (#201). What only looks a little like one, such as the end of a bar with six sides and a socket in it, is a view until the person
//! says something else.
//! Provenance: original code; plane geometry.

use super::Given;
use super::frame::from_line;
use super::heaps::Heap;
use super::outer::{Loop, outer_loop};
use super::ovals::seen_aslant;
use super::page::{Arc, Line, P, TOUCH, View, dist};
use super::views::{owners, parts};
use crate::file::Kind;

/// The shapes, by their numbers from 0, that are sure to be pictures of the part: each stands alone, and no size is at it. When all
/// shapes look like pictures, none is one. The builder and the sketches of a drawing without a part both go by it.
pub fn pictures(shapes: &[Heap], sizes: &[Given]) -> Vec<usize> {
    let alone = parts(shapes).into_iter().filter(|p| p.len() == 1);
    let mut out: Vec<usize> = alone.flatten().collect();
    out.retain(|i| is_picture(&shapes[*i]));
    if out.is_empty() || out.len() == shapes.len() {
        return Vec::new();
    }
    for s in sizes.iter().filter(|s| s.kind != Kind::Note) {
        let its = owners(s, shapes);
        out.retain(|i| !its.contains(i));
    }
    out
}

/// The edges run aslant, and the corner of the block that is nearest to the eye is there. Or its circles are ellipses.
fn is_picture(shape: &Heap) -> bool {
    aslant(shape) && front_corner(shape) || !has_square_edges(shape) && seen_aslant(shape)
}

/// Whether some edges run level and others upright, as in a view with two holes in a slanted face. In a picture of a round part at most
/// one of the two ways is seen so. The steps of a curve are shorter, or a little aslant.
fn has_square_edges(shape: &Heap) -> bool {
    let runs = |k: usize| {
        let long = |(a, b): &Line| (a[k] - b[k]).abs() < 0.02 && dist(*a, *b) > 10.0;
        shape.lines.iter().any(long)
    };
    runs(0) && runs(1)
}

fn way(a: P, b: P) -> P {
    let long = dist(a, b).max(1e-9);
    [(b[0] - a[0]) / long, (b[1] - a[1]) / long]
}

fn dot(a: &P, b: &P) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

/// Whether the edges run in two directions aslant that are not square to each other, three or more in each. A section has only
/// one direction.
fn aslant(shape: &Heap) -> bool {
    let mut ways: Vec<(P, usize)> = Vec::new();
    for (a, b) in &shape.lines {
        let way = way(*a, *b);
        if dist(*a, *b) < 2.0 || way[0].abs() < 0.05 || way[1].abs() < 0.05 {
            continue;
        }
        let same = |w: &P| (w[0] * way[1] - w[1] * way[0]).abs() < 0.01;
        match ways.iter_mut().find(|w| same(&w.0)) {
            Some(w) => w.1 += 1,
            None => ways.push((way, 1)),
        }
    }
    ways.retain(|w| w.1 >= 3);
    let pair = |i: usize| (0..i).any(|k| dot(&ways[i].0, &ways[k].0).abs() >= 0.05);
    (0..ways.len()).any(pair)
}

/// Whether three edges, and no more, meet inside of the outline, none of them less than square to another one, and two or more run
/// from there to the outline; the third one can end at a step. At the end of a bar each corner of an inner shape has one such
/// edge or none, because the others lead on around that shape, and in a point six edges meet.
fn front_corner(shape: &Heap) -> bool {
    let Ok(Loop::Corners(all)) = outer_loop(&View::new(shape.lines.clone(), &shape.arcs)) else {
        return false;
    };
    let mut rim: Vec<Line> = Vec::new();
    for (i, c) in all.iter().enumerate() {
        match &c.arc {
            Some(arc) => rim.extend(Arc::pieces(arc)),
            None => rim.push((c.at, all[(i + 1) % all.len()].at)),
        }
    }
    let on_rim = |p: P| rim.iter().any(|l| from_line(p, *l) < TOUCH);
    let is_front = |p: P| {
        let mut far: Vec<P> = Vec::new();
        for l in shape.lines.iter().filter(|l| from_line(p, **l) < TOUCH) {
            let other = match (dist(p, l.0) < TOUCH, dist(p, l.1) < TOUCH) {
                (true, true) => continue,
                (true, false) => l.1,
                (false, true) => l.0,
                (false, false) => return false, // it goes on through the corner
            };
            // The same edge once more is no other one.
            if !far.iter().any(|q| dist(*q, other) < TOUCH) {
                far.push(other);
            }
        }
        let ways: Vec<P> = far.iter().map(|q| way(p, *q)).collect();
        let apart = |a: &P, b: &P| (-0.99..0.05).contains(&dot(a, b));
        ways.len() == 3
            && (0..3).all(|i| apart(&ways[i], &ways[(i + 1) % 3]))
            && far.iter().filter(|q| on_rim(**q)).count() >= 2
    };
    let mut ends = shape.lines.iter().flat_map(|l| [l.0, l.1]);
    ends.any(|p| !on_rim(p) && is_front(p))
}
