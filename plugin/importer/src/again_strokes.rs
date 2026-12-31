//! The strokes of the page as the check takes them (slices/11-check): each by its pen, and those that the builder takes for edges.
//! Provenance: original code.

use pdf2sc_check::flat::Path;
use pdf2sc_check::given::Stroke;
use pdf2sc_plugin::build::page::MARK_OFF;
use pdf2sc_plugin::build::sheet::Sheet;
use pdf2sc_plugin::file::{Dash, File};

/// Dashes as the check knows a hidden line and a middle line by: the file says only which of them it is.
const DASHES: [f64; 2] = [4.0, 2.0];
const CHAIN: [f64; 4] = [10.0, 2.0, 2.0, 2.0];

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

/// The strokes of the page by their pen. `turned`: the builder has read it on a turned page.
pub fn strokes(file: &File, sheet: &Sheet, turned: bool) -> Vec<Stroke> {
    if turned {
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
    as_wide_as_edges(&mut out, sheet);
    out
}

/// Some sheets draw their holes thinner than the outline. What the builder takes for an edge is one here too, as wide as the widest;
/// what it does not take stays as it is drawn, so that it is still missed when it is an edge.
fn as_wide_as_edges(strokes: &mut [Stroke], sheet: &Sheet) {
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
}
