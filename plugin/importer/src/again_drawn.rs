//! Two ways to draw a hole that the check of slice 11 has no word for, taken as the look of the builder takes them. A sheet draws a
//! thread at its core, its drill or its outside, and the part has the drilled hole: the lines of a thread are put to where that hole
//! is, and only those. And a drill may be drawn on through its wider mouth, where the part has nothing: that piece of a dashed line is
//! left out. A round of another size than the thread can have stays, and so does each line that the part has where it is drawn.
//! Provenance: original code; plane geometry. What belongs to a thread or a mouth is said by `look_thread.rs` and `look_mouth.rs` in
//! `plugin/src/build` of this repository.

use pdf2sc_check::flat::Path;
use pdf2sc_check::given::{Look, Stroke};
use pdf2sc_plugin::build::look::{Built, NEAR, built};
use pdf2sc_plugin::build::look_mouth::through_the_mouth;
use pdf2sc_plugin::build::look_thread::as_built;
use pdf2sc_plugin::build::page::{Arc, Line, P};
use pdf2sc_plugin::build::sheet::{Lines, Sheet};
use serde_json::Value;

/// Places along a line at which it is asked whether the part has it.
const LOOKS: u32 = 12;

fn along((a, b): &Line, t: f64) -> P {
    [0, 1].map(|k| a[k] + (b[k] - a[k]) * t)
}

fn has(part: &Built, line: &Line) -> bool {
    let at = |n: u32| (f64::from(n) + 0.5) / f64::from(LOOKS);
    (0..LOOKS).all(|n| part.any(along(line, at(n))))
}

/// The line of a stroke, or its arc.
fn lines(stroke: &Stroke) -> Lines {
    let mut on = Lines::default();
    match stroke.path {
        Path::Line { a, b } => on.lines.push((a, b)),
        Path::Arc { c, r, from, sweep } => on.arcs.push(Arc {
            centre: c,
            radius: r,
            from,
            sweep,
            id: 0,
            other: None,
        }),
    }
    on
}

/// What is left of a line without its pieces that lie on one of the others.
fn without(line: Line, others: &[Line]) -> Vec<Line> {
    let mut left = vec![line];
    for (p, q) in others {
        let cut = |one: Line| {
            let way = [one.1[0] - one.0[0], one.1[1] - one.0[1]];
            let long = way[0].hypot(way[1]);
            let from = |p: &P| [p[0] - one.0[0], p[1] - one.0[1]];
            let beside = |p: &P| (from(p)[0] * way[1] - from(p)[1] * way[0]).abs() / long;
            let share = |p: &P| (from(p)[0] * way[0] + from(p)[1] * way[1]) / (long * long);
            if long < NEAR || beside(p) > NEAR || beside(q) > NEAR {
                return vec![one];
            }
            let (low, high) = (share(p).min(share(q)), share(p).max(share(q)));
            let pieces = [(0.0, low.min(1.0)), (high.max(0.0), 1.0)];
            let long_enough = pieces.iter().filter(|(s, t)| (t - s) * long > NEAR);
            let of = |&(s, t): &(f64, f64)| (along(&one, s), along(&one, t));
            long_enough.map(of).collect()
        };
        left = left.into_iter().flat_map(cut).collect();
    }
    left
}

/// The strokes, those of a hole as the part has it. `shots`: the part as the look has it, a picture for each view. `unit`: mm of one
/// unit of the sheet.
pub fn as_the_part(
    strokes: Vec<Stroke>,
    (sheet, shots): (&Sheet, &[Value]),
    looks: &[Look],
    unit: f64,
) -> Vec<Stroke> {
    let Ok((_, parts)) = built(sheet, shots) else {
        return strokes;
    };
    let mut strokes = strokes;
    for (i, (look, part)) in looks.iter().zip(&parts).enumerate() {
        let mouths = through_the_mouth(&part.hidden).lines;
        let mut out = Vec::new();
        for mut stroke in strokes {
            if !look_has(look, &stroke) {
                out.push(stroke);
                continue;
            }
            if !sheet.threads.is_empty() {
                let there = |line: &Line| has(part, line);
                let scale = look.scale / unit;
                let on = as_built(&lines(&stroke), i, &part.view, sheet, scale, there);
                if let Some(&(a, b)) = on.lines.first() {
                    stroke.path = Path::Line { a, b };
                }
                if let (Path::Arc { r, .. }, Some(its)) = (&mut stroke.path, on.arcs.first()) {
                    *r = its.radius;
                }
            }
            match stroke.path {
                Path::Line { a, b } if !stroke.dash.is_empty() && !mouths.is_empty() => {
                    out.extend(without((a, b), &mouths).into_iter().map(|(a, b)| Stroke {
                        path: Path::Line { a, b },
                        ..stroke.clone()
                    }));
                }
                _ => out.push(stroke),
            }
        }
        strokes = out;
    }
    strokes
}

/// Whether a stroke lies in this view.
pub fn look_has(look: &Look, stroke: &Stroke) -> bool {
    let ([x, y], a) = (stroke.path.at(0.5), look.area);
    a.left - 1.0 < x && x < a.right + 1.0 && a.top - 1.0 < y && y < a.bottom + 1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_piece_on_the_other_line_goes() {
        let wall = ([10.0, 0.0], [10.0, 30.0]);
        let left = without(wall, &[([10.0, 12.0], [10.0, 0.0])]);
        assert_eq!(left, [([10.0, 12.0], [10.0, 30.0])]);
        // A line beside it, or one that ends where it begins, takes nothing.
        let others = [([14.0, 0.0], [14.0, 12.0]), ([10.0, -9.0], [10.0, 0.0])];
        assert_eq!(without(wall, &others), [wall]);
        assert!(without(wall, &[([10.0, -1.0], [10.0, 31.0])]).is_empty());
    }
}
