//! The strokes of the page as the check takes them (slices/11-check): each by its pen, and those that the builder takes for edges.
//! Provenance: original code.

use pdf2sc_check::flat::Path;
use pdf2sc_check::given::Stroke;
use pdf2sc_plugin::build::by_kind::groups;
use pdf2sc_plugin::build::given::Turn;
use pdf2sc_plugin::build::page::{MARK_OFF, View, near};
use pdf2sc_plugin::build::plan::Plan;
use pdf2sc_plugin::build::sheet::{Sheet, Shown};
use pdf2sc_plugin::file::{Dash, File};

/// Dashes as the check knows a hidden line and a middle line by: the file says only which of them it is.
const DASHES: [f64; 2] = [4.0, 2.0];
const CHAIN: [f64; 4] = [10.0, 2.0, 2.0, 2.0];
/// A line narrower than this share of the edges is none for the check (ink.rs there).
const THIN: f64 = 0.8;

/// The lines of the views as the builder has sorted them, for a part that it reads on a page turned by a quarter: the file has the
/// page as it is.
fn sorted(sheet: &Sheet) -> Vec<Stroke> {
    let mut out = Vec::new();
    for view in &sheet.views {
        let kinds = [
            (&view.seen, 1.0, &[][..]),
            (&view.hidden, 0.5, &DASHES),
            (&view.middles, 0.5, &CHAIN),
        ];
        for (all, width, dash) in kinds {
            let lines = all.lines.iter().map(|&(a, b)| Path::Line { a, b });
            let arcs = all.arcs.iter().map(|c| Path::Arc {
                c: c.centre,
                r: c.radius,
                from: c.from,
                sweep: c.sweep,
            });
            out.extend(lines.chain(arcs).map(|path| Stroke {
                path,
                width,
                dash: dash.to_vec(),
            }));
        }
    }
    out
}

/// Where the note of a hole names a thread, the dashed lines in the views are those that the look of the builder compares: without the end
/// of the thread and where it runs out, and drawn through where the words say so (tap_marks.rs, tap_words.rs), which has its own row.
/// `full`: the pens that draw full lines. Another one draws each dash as a line of its own (dashes.rs). Where a pen draws dashes and other
/// lines, the builder has no hidden line in the view, and it is one without them here too.
/// `edges`: how wide the edges are.
fn as_drilled(strokes: &mut Vec<Stroke>, sheet: &Sheet, full: &[f64], edges: f64) {
    let bare = |s: &Shown| s.hidden.lines.is_empty() && s.hidden.arcs.is_empty();
    let views: Vec<(View, bool)> = sheet.views.iter().map(|v| (v.view(), bare(v))).collect();
    let is_full = |s: &Stroke| full.iter().any(|w| near(*w, s.width, 1e-6));
    let gone = |s: &Stroke| {
        let solid = s.dash.is_empty();
        let hidden = s.dash == DASHES || solid && !is_full(s);
        views.iter().any(|(v, bare)| match s.path {
            Path::Line { a, b } => {
                let thin = solid && s.width < THIN * edges;
                (hidden || *bare && thin) && v.holds(&a) && v.holds(&b)
            }
            Path::Arc { c, .. } => hidden && v.holds(&c),
        })
    };
    strokes.retain(|s| !gone(s));
    strokes.extend(sorted(sheet).into_iter().filter(|s| s.dash == DASHES));
}

/// The strokes of the page by their pen. What the builder has read on a turned page is taken as it has sorted it.
pub fn strokes(file: &File, plan: &Plan) -> Vec<Stroke> {
    let sheet = &plan.sheet;
    if plan.stands {
        return sorted(sheet);
    }
    let mut out = Vec::new();
    for kind in file.drawing.lines.as_deref().unwrap_or_default() {
        let dash = match kind.dash {
            Dash::None => &[][..],
            Dash::Dash => &DASHES,
            Dash::Chain => &CHAIN,
        };
        let lines = kind.lines.iter().map(|&[x, y, u, v]| Path::Line {
            a: [x, y],
            b: [u, v],
        });
        let arcs = kind.arcs.iter().map(|&[x, y, r, from, sweep]| Path::Arc {
            c: [x, y],
            r,
            from,
            sweep,
        });
        out.extend(lines.chain(arcs).map(|path| Stroke {
            path,
            width: kind.width,
            dash: dash.to_vec(),
        }));
    }
    let edges = as_wide_as_edges(&mut out, sheet);
    if let (false, Ok(turn)) = (plan.taps.is_empty(), Turn::new(file.drawing.turn)) {
        let full = groups(&file.drawing, &turn).into_iter();
        let full: Vec<f64> = full.filter(|g| !g.dash).map(|g| g.width).collect();
        as_drilled(&mut out, sheet, &full, edges);
    }
    out
}

/// Some sheets draw their holes thinner than the outline. What the builder takes for an edge is one here too, as wide as the widest;
/// what it does not take stays as it is drawn, so that it is still missed when it is an edge. Says how wide that is.
fn as_wide_as_edges(strokes: &mut [Stroke], sheet: &Sheet) -> f64 {
    let edges = sorted(sheet).into_iter().filter(|s| s.dash.is_empty());
    let edges: Vec<Path> = edges.map(|s| s.path).collect();
    let on = |s: &Stroke| {
        let lies = |e: &Path| {
            let all = [0.0, 0.5, 1.0].iter();
            e.is_round() == s.path.is_round() && { all }.all(|t| e.off(s.path.at(*t)) < MARK_OFF)
        };
        s.dash.is_empty() && edges.iter().any(lies)
    };
    let its: Vec<usize> = (0..strokes.len()).filter(|i| on(&strokes[*i])).collect();
    let widest = its.iter().map(|i| strokes[*i].width).fold(0.0, f64::max);
    for i in its {
        strokes[i].width = widest;
    }
    widest
}

#[cfg(test)]
mod tests {
    use crate::again_tests::tried_from;
    use crate::answers_tests::common::sheet::tapped_plate;
    use crate::tried::Doubt;

    /// M3 through 10 mm, 3 points for a mm. From the side its thread ends after 6 mm, with a line across: that is no edge of the part.
    #[test]
    fn the_end_of_a_thread_from_the_side_is_no_difference() {
        let mut d = tapped_plate(10.0, "M3 THRU");
        for y in [205.5, 214.5] {
            d.dashed.push([440.0, y, 458.0, y]);
        }
        d.dashed.push([458.0, 205.5, 458.0, 214.5]);
        let made = tried_from(d.file(), None, Doubt::Stop).expect("a part");
        assert!(made.built.again.is_some() && made.guesses.differs.is_empty());
        // Each dash can be a line of its own, in a thin pen.
        let mut single = d.file();
        let kinds = single["drawing"]["lines"].as_array_mut().expect("lines");
        for kind in kinds.iter_mut().filter(|k| k["dash"] == "dash") {
            let all = kind["lines"].as_array().expect("lines").iter();
            let ends = all.map(|l| [0, 1, 2, 3].map(|i| l[i].as_f64().expect("a number")));
            let dashes = |[x, y, u, v]: [f64; 4]| {
                let long = (u - x).hypot(v - y);
                let n = (long / 3.0).round() as u32;
                let part = move |i: u32| f64::from(i) * (1.0 - 2.0 / long) / f64::from(n - 1);
                let at = move |t: f64| [x + (u - x) * t, y + (v - y) * t];
                (0..n).map(move |i| [at(part(i)), at(part(i) + 2.0 / long)])
            };
            let short: Vec<_> = ends
                .flat_map(dashes)
                .map(|[a, b]| [a[0], a[1], b[0], b[1]])
                .collect();
            kind["lines"] = serde_json::json!(short);
            kind["dash"] = "none".into();
        }
        let made = tried_from(single.clone(), None, Doubt::Stop).expect("a part");
        assert!(made.built.again.is_some() && made.guesses.differs.is_empty());
        // The same pen draws a line of a size as well: the builder has no hidden lines then, and nothing to compare.
        let kinds = single["drawing"]["lines"].as_array_mut().expect("lines");
        let thin = kinds.last_mut().expect("the dashes");
        let all = thin["lines"].as_array_mut().expect("lines");
        all.push(serde_json::json!([100.0, 320.0, 340.0, 320.0]));
        let made = tried_from(single, None, Doubt::Stop).expect("a part");
        assert!(made.built.again.is_some() && made.guesses.differs.is_empty());
        // The same line beside the hole is of no thread.
        d.dashed.push([458.0, 235.5, 458.0, 244.5]);
        assert!(tried_from(d.file(), None, Doubt::Stop).is_err());
    }
}
