//! What the planner starts from: the lines of the page by their kind.
//! Provenance: original code; the fields are those of docs/format.md.

use super::dashes::put_together;
use super::drawn_turns::without_turns;
use super::given::Turn;
use super::page::{Arc, Group};
use super::round_edges::whole_edges;
use super::settled::times;
use super::strokes::whole_rounds;
use super::twice::once;
use super::{known, work};
use crate::file::{Dash, Drawing, LineKind};

/// The lines of the page as it is turned. Lines of one kind are one group, however the file has them: what the
/// outlines are is found by their kind, and nothing of that kind may get lost. A round in pieces is put together.
pub fn groups(drawing: &Drawing, turn: &Turn) -> Vec<Group> {
    let lines = drawing.lines.as_deref().unwrap_or_default();
    let by = drawing.larger.unwrap_or(1.0);
    known::groups(lines, [turn.cos, turn.sin, by], || {
        if drawing.larger.is_none() {
            return by_kind(lines, turn);
        }
        // Dashes and strokes are put together by distances on the paper (settled.rs).
        let mut out = by_kind(&times(lines, 1.0 / by), turn);
        out.iter_mut().for_each(|g| g.grow(by));
        out
    })
}

pub fn by_kind(lines: &[LineKind], turn: &Turn) -> Vec<Group> {
    work::grouped();
    let mut out: Vec<Group> = Vec::new();
    for l in lines {
        let (dash, chain) = (l.dash != Dash::None, l.dash == Dash::Chain);
        let same = |g: &Group| (g.width, g.dash, g.chain) == (l.width, dash, chain);
        let i = out.iter().position(same).unwrap_or_else(|| {
            out.push(Group {
                width: l.width,
                dash,
                chain,
                lines: Vec::new(),
                arcs: Vec::new(),
                turns: 0,
                threads: Vec::new(),
            });
            out.len() - 1
        });
        let group = &mut out[i];
        let line = |&[x, y, u, v]: &[f64; 4]| (turn.at([x, y]), turn.at([u, v]));
        group.lines.extend(l.lines.iter().map(line));
        for &[x, y, radius, from, sweep] in &l.arcs {
            group.arcs.push(Arc {
                centre: turn.at([x, y]),
                radius,
                from: from + turn.by,
                sweep,
                id: group.arcs.len(),
                other: None,
            });
        }
    }
    // A dash that is drawn twice touches its double, and no gap would be found.
    out.iter_mut().for_each(once);
    put_together(&mut out);
    // Before the rounds: the end of a turn looks like a piece of one.
    out.iter_mut().filter(|g| !g.dash).for_each(without_turns);
    out.iter_mut().for_each(whole_rounds);
    out.iter_mut().filter(|g| !g.dash).for_each(whole_edges);
    // The near and the far half of a round are the same line now.
    out.iter_mut().for_each(once);
    out
}
