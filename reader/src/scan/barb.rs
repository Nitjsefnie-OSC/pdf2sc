//! Tells what is left of an arrow head or of a thick line, when the long lines are taken out of a picture, from a digit.
//! Provenance: port of `web/page/scan.js`, of this repository.

use super::grey::{Ink, Piece};

/// Is this left of an arrow or of a thick line that was taken out? It lies along that line, and it is one pixel thin
/// (the edge of the line) or narrows to one end (a barb). A 1 beside a line does neither.
pub fn is_barb(ink: &Ink, id: &[u16], p: &Piece) -> bool {
    let (w, h) = (p.wide(), p.high());
    if 10 * w.min(h) > 4 * w.max(h) {
        return false;
    }
    let at = |along: usize, across: usize| {
        if w > h {
            across * ink.w + along
        } else {
            along * ink.w + across
        }
    };
    let [[from, to], [low, high]] = if w > h {
        [[p.x0, p.x1], [p.y0, p.y1]]
    } else {
        [[p.y0, p.y1], [p.x0, p.x1]]
    };
    let beside = |c: usize| {
        let gone = |i: usize| ink.b.get(i) == Some(&1) && id[i] == 0;
        (from..=to).filter(|k| gone(at(*k, c))).count()
    };
    let touch = beside(low.saturating_sub(1)).max(beside(high + 1));
    let third = w.max(h) / 3;
    let mass = |a: usize, b: usize| {
        (a..=b)
            .flat_map(|k| (low..=high).map(move |c| (k, c)))
            .filter(|(k, c)| id[at(*k, *c)] == p.id)
            .count()
    };
    let (one, two) = (mass(from, from + third), mass(to - third, to));
    let is_edge = 10 * p.n <= 13 * w.max(h);
    2 * touch > w.max(h) && (is_edge || 100 * one.max(two) > 135 * one.min(two))
}
