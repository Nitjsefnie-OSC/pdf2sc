//! A thread on the drawing and the drilled hole of the part, for the look afterwards: a drawing shows a thread at its drill,
//! at its core or at its outside, and often at two of them. The part has the drilled hole.
//! Provenance: original code; plane geometry.

use super::page::{Line, View, dist, near};
use super::sheet::{Lines, Marked, Sheet, Shown};
use super::sides::{place_on, runs, toward};
use super::unplaced::Threaded;

/// A thread, the view that shows it from above, and the radius of the built hole in points.
struct Hole<'a> {
    thread: &'a Threaded,
    from: &'a Shown,
    built: f64,
}

impl Hole<'_> {
    /// Whether a wall so far from the middle is one of this thread.
    fn has(&self, off: f64) -> bool {
        let low = 0.85 * self.built.min(self.thread.drawn);
        let high = self.thread.outside.max(self.built);
        low - 0.1 < off && off < high + 0.1
    }

    /// The line at the wall of the built hole; None when it is no line of this thread.
    fn moved(&self, line: &Line, view: &View) -> Option<Line> {
        let k = (0..2).find(|k| near(line.0[*k], line.1[*k], 0.05))?;
        let (axis, at) = place_on(view, k, line.0[k]);
        let from = self.from.view();
        let j = (0..2).find(|j| runs(from.role)[*j].0 == axis)?;
        let off = at - place_on(&from, j, self.thread.middle[j]).1;
        let by = (self.built * off.signum() - off) * runs(view.role)[k].1;
        let mut out = *line;
        out.0[k] += by;
        out.1[k] += by;
        self.has(off.abs()).then_some(out)
    }
}

/// The lines of a view of the drawing, those of a thread moved to where the drilled hole is. `there`: whether the part has
/// this line as it is drawn; then it stays. `scale`: points for a mm.
pub fn as_built(
    on: &Lines,
    view: &View,
    sheet: &Sheet,
    scale: f64,
    there: impl Fn(&Line) -> bool,
) -> Lines {
    let hole = |thread: &'_ Threaded| {
        let radius = sheet.sizes.iter().find_map(|m| match m {
            Marked::Round(size, r, ..) if *size == thread.size => Some(r * scale),
            _ => None,
        });
        Some((thread.view, radius?))
    };
    let holes: Vec<Hole> = sheet
        .threads
        .iter()
        .filter_map(|thread| {
            let (view, built) = hole(thread)?;
            let from = sheet.views.get(view)?;
            Some(Hole {
                thread,
                from,
                built,
            })
        })
        .collect();
    let mut out = on.clone();
    let look = |v: &View| toward(v.role).0;
    let (above, beside): (Vec<&Hole>, Vec<&Hole>) = holes
        .iter()
        .partition(|h| look(&h.from.view()) == look(view));
    for c in &mut out.arcs {
        let at = |h: &&&Hole| dist(c.centre, h.thread.middle) < 1.0 && h.has(c.radius);
        if let Some(h) = above.iter().find(at) {
            c.radius = h.built;
        }
    }
    for line in out.lines.iter_mut().filter(|l| !there(l)) {
        if let Some(moved) = beside.iter().find_map(|h| h.moved(line, view)) {
            *line = moved;
        }
    }
    out
}
