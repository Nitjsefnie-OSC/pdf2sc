//! The edge of an area on the page (#362): around its cells, with each round or cut corner in the place of the square one.
//! Provenance: original code; plane geometry.

use super::super::outer::{Corner as At, Loop};
use super::super::page::{Arc, P, TOUCH, View, dist};
use super::super::{Res, stop};
use super::grid::Net;
use super::shape::{Cells, corner_in};
use super::squares::STRANGE;
use std::collections::BTreeMap;
use std::f64::consts::PI;

/// The places around the cells, each once, only where the edge turns.
fn around(cells: Cells, own: &[bool]) -> Res<Vec<[usize; 2]>> {
    let mut next: BTreeMap<[usize; 2], [usize; 2]> = BTreeMap::new();
    let is = |x: Option<usize>, y: Option<usize>| match (x, y) {
        (Some(x), Some(y)) => x < cells.0[0] && y < cells.0[1] && own[cells.at([x, y])],
        _ => false,
    };
    let strange = || stop(STRANGE, "");
    for [x, y] in cells.all().filter(|c| own[cells.at(*c)]) {
        let sides = [
            (is(Some(x), y.checked_sub(1)), [x, y], [x + 1, y]),
            (is(Some(x + 1), Some(y)), [x + 1, y], [x + 1, y + 1]),
            (is(Some(x), Some(y + 1)), [x + 1, y + 1], [x, y + 1]),
            (is(x.checked_sub(1), Some(y)), [x, y + 1], [x, y]),
        ];
        for (_, from, to) in sides.into_iter().filter(|s| !s.0) {
            // Two cells that meet in a corner only.
            if next.insert(from, to).is_some() {
                return Err(strange());
            }
        }
    }
    let start = *next.keys().next().ok_or_else(strange)?;
    let mut all = vec![start];
    let mut at = start;
    while let Some(to) = next.remove(&at) {
        if to == start {
            break;
        }
        all.push(to);
        at = to;
    }
    // A gap inside has an edge of its own.
    if !next.is_empty() {
        return Err(strange());
    }
    let n = all.len();
    let turns = |i: &usize| {
        let (a, b) = (all[(i + n - 1) % n], all[(i + 1) % n]);
        a[0] != b[0] && a[1] != b[1]
    };
    Ok((0..n).filter(turns).map(|i| all[i]).collect())
}

/// One corner of the net on the page: where it begins, where it ends, and its round.
fn turned(net: &Net, corner: usize, before: P) -> (P, P, Option<Arc>) {
    let c = &net.corners[corner];
    let [a, b] = c.ends;
    if dist(a, before) < dist(b, before) {
        (a, b, c.arc)
    } else {
        (b, a, c.arc)
    }
}

/// Whether an arc is walked from its start when it is gone from a to b, a quarter further on.
fn is_forward(arc: &Arc, a: P, b: P) -> bool {
    let angle = |p: P| (p[1] - arc.centre[1]).atan2(p[0] - arc.centre[0]);
    let turn = (angle(b) - angle(a)).rem_euclid(2.0 * PI);
    turn < PI
}

/// The edge of these cells of a view. `outer`: the edge of the whole part there, whose round corners an area below it leaves square.
/// The corners of the net that it has are added to `used`.
pub fn edge(
    (net, v, view): (&Net, &View, usize),
    own: &[bool],
    outer: Option<&[bool]>,
    used: &mut Vec<usize>,
) -> Res<Loop> {
    let places = around(Cells(net.cells(view)), own)?;
    let on_page = |p: [usize; 2]| [0, 1].map(|k| net.on_page(view, v, k, p[k]));
    let mut out: Vec<At> = Vec::new();
    let n = places.len();
    for (i, place) in places.iter().enumerate() {
        let its = (0..net.corners.len()).find(|c| {
            let corner = &net.corners[*c];
            let is_mine = corner.view == view && corner.at == *place;
            is_mine
                && corner_in(net, *c, own).is_some()
                && outer.is_none_or(|o| corner_in(net, *c, o) != Some(true))
        });
        let Some(corner) = its else {
            out.push(At {
                at: on_page(*place),
                arc: None,
                forward: true,
            });
            continue;
        };
        used.push(corner);
        let (from, to, arc) = turned(net, corner, on_page(places[(i + n - 1) % n]));
        out.push(At {
            at: from,
            arc,
            forward: arc.is_none_or(|a| is_forward(&a, from, to)),
        });
        out.push(At {
            at: to,
            arc: None,
            forward: true,
        });
    }
    Ok(joined(out))
}

/// Without the straight pieces between two corners that touch, and with the quarters of one round as one.
fn joined(all: Vec<At>) -> Loop {
    let mut out: Vec<At> = Vec::new();
    let n = all.len();
    for (i, c) in all.iter().enumerate() {
        if c.arc.is_some() || dist(c.at, all[(i + 1) % n].at) >= TOUCH {
            out.push(*c);
        }
    }
    let n = out.len();
    let id = |i: usize| out[i % n].arc.map(|a| a.id);
    let goes_on = |i: usize| id(i).is_some() && id(i) == id(i + n - 1);
    if let Some(arc) = out[0].arc.filter(|_| (0..n).all(goes_on)) {
        return Loop::Circle(arc);
    }
    Loop::Corners((0..n).filter(|i| !goes_on(*i)).map(|i| out[i]).collect())
}

/// The piece that a round or a straight cut takes from a square corner.
pub fn cut_off(net: &Net, v: &View, corner: usize) -> Loop {
    let c = &net.corners[corner];
    let at = [0, 1].map(|k| net.on_page(c.view, v, k, c.at[k]));
    let [a, b] = c.ends;
    let straight = |at: P| At {
        at,
        arc: None,
        forward: true,
    };
    let round = At {
        at: b,
        arc: c.arc,
        forward: c.arc.is_none_or(|arc| is_forward(&arc, b, a)),
    };
    Loop::Corners(vec![straight(at), round, straight(a)])
}
