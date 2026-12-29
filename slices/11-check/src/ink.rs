//! Which strokes of a view are its outline. One rule, by the pen and not by what a stroke may mean: an edge that is seen is
//! thick; an edge that is hidden is a row of dashes that are all alike; all else (lines of sizes, hatching, centre lines with
//! their long and short dashes) is thin and no part of the outline. Where each dash is a stroke of its own, a row of at
//! least three alike in one run is found again.
//! Provenance: original code. That a sheet has a thick and a thin line, and what each is for, is ISO 128 as
//! docs/standards of this repository retells it; plugin/src/build/sheet.rs sorts lines by width and dashes in the same spirit.

use crate::flat::Path;
use crate::geo::{P2, far};
use crate::given::{Look, Stroke};

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Ink {
    pub thick: Vec<Path>,
    /// Hidden edges, as far as dashes say so.
    pub dashed: Vec<Path>,
    /// All that is not thick, dashed ones too.
    pub thin: Vec<Path>,
    /// The longest gap between two dashes that are strokes of their own; 0 where a dashed line is one stroke.
    pub gap: f64,
}

/// No tick of an arrow is longer, in points.
const TICK: f64 = 12.0;

fn inside(look: &Look, p: P2, grow: f64) -> bool {
    let a = look.area;
    p[0] >= a.left - grow
        && p[0] <= a.right + grow
        && p[1] >= a.top - grow
        && p[1] <= a.bottom + grow
}

fn in_view(look: &Look, path: &Path, grow: f64) -> bool {
    inside(look, path.at(0.5), grow)
        && (path.is_round()
            || (inside(look, path.at(0.0), grow) && inside(look, path.at(1.0), grow)))
}

/// The width of the thick line of a sheet: the widest that carries a tenth of the full lines in the views. And whether the
/// sheet has a thinner one at all; without one, a line of a size cannot be told from an edge.
pub fn thick_width(strokes: &[Stroke], views: &[Look]) -> (f64, bool) {
    let mut widths: Vec<(f64, f64)> = Vec::new();
    let mut all = 0.0;
    for s in strokes
        .iter()
        .filter(|s| s.dash.is_empty() && views.iter().any(|v| in_view(v, &s.path, 1.0)))
    {
        all += s.path.long();
        match widths.iter_mut().find(|w| (w.0 - s.width).abs() < 0.005) {
            Some(found) => found.1 += s.path.long(),
            None => widths.push((s.width, s.path.long())),
        }
    }
    let thick = widths
        .iter()
        .filter(|w| w.1 >= 0.1 * all)
        .map(|w| w.0)
        .fold(0.0, f64::max);
    let thinner = strokes.iter().any(|s| s.width < 0.8 * thick);
    (thick, thinner)
}

/// A dash: one stroke, or the strokes that follow each other without a gap (a dash on a round is drawn as short lines).
struct Dash {
    paths: Vec<Path>,
    begin: P2,
    end: P2,
    long: f64,
}

fn way(a: P2, b: P2) -> P2 {
    let l = far(a, b).max(1e-12);
    [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
}

fn bend(u: P2, v: P2) -> f64 {
    (u[0] * v[0] + u[1] * v[1]).clamp(-1.0, 1.0).acos()
}

/// The dashes that stand in a row of at least three alike, and the longest gap in such a row.
fn rows(thin: &[Path]) -> (Vec<Path>, f64) {
    let mut dashes: Vec<Dash> = Vec::new();
    for path in thin {
        let Path::Line { a, b } = *path else { continue };
        match dashes.last_mut() {
            // It goes on where the last one ended, nearly straight: the same dash.
            Some(last)
                if far(last.end, a) < 0.02 && bend(way(last.begin, last.end), way(a, b)) < 0.5 =>
            {
                last.paths.push(*path);
                last.long += far(a, b);
                last.end = b;
            }
            _ => dashes.push(Dash {
                paths: vec![*path],
                begin: a,
                end: b,
                long: far(a, b),
            }),
        }
    }
    let n = dashes.len();
    // The dash that follows each one in its row: a little way ahead, in the same direction, and not longer.
    let next: Vec<Option<usize>> = (0..n)
        .map(|i| {
            let d = &dashes[i];
            let ahead = d
                .paths
                .last()
                .map_or([1.0, 0.0], |p| way(p.at(0.0), p.at(1.0)));
            (0..n)
                .filter(|&j| j != i)
                .filter(|&j| {
                    let e = &dashes[j];
                    let gap = far(d.end, e.begin);
                    let first = e
                        .paths
                        .first()
                        .map_or([1.0, 0.0], |p| way(p.at(0.0), p.at(1.0)));
                    gap > 0.02
                        && gap <= 0.9 * d.long
                        && e.long <= 1.34 * d.long
                        && bend(ahead, way(d.end, e.begin)) < 0.5
                        && bend(ahead, first) < 0.5
                })
                .min_by(|&a, &b| {
                    far(d.end, dashes[a].begin).total_cmp(&far(d.end, dashes[b].begin))
                })
        })
        .collect();
    let mut first = vec![true; n];
    next.iter().flatten().for_each(|&j| first[j] = false);
    let (mut out, mut widest) = (Vec::new(), 0.0f64);
    for start in (0..n).filter(|&i| first[i]) {
        let mut row = vec![start];
        while let Some(j) = next[row[row.len() - 1]].filter(|j| !row.contains(j)) {
            row.push(j);
        }
        // A centre line, long and short by turns, is no such row.
        // At least three are as long as the first; only the last one may be shorter, where the line ends.
        let full = row
            .iter()
            .filter(|&&i| dashes[i].long >= 0.75 * dashes[start].long)
            .count();
        let alike = full >= 3
            && full + 1 >= row.len()
            && row[..row.len() - 1]
                .iter()
                .all(|&i| dashes[i].long >= 0.75 * dashes[start].long);
        // And the gaps are alike too: two lines that happen to follow each other are no row.
        let gaps: Vec<f64> = row
            .windows(2)
            .map(|pair| far(dashes[pair[0]].end, dashes[pair[1]].begin))
            .collect();
        let (least, most) = (
            gaps.iter().copied().fold(f64::INFINITY, f64::min),
            gaps.iter().copied().fold(0.0, f64::max),
        );
        if row.len() >= 3 && alike && most <= 1.5 * least {
            widest = widest.max(most);
            out.extend(row.iter().flat_map(|&i| dashes[i].paths.iter().copied()));
        }
    }
    (out, widest)
}

/// The ink of one view. `thick`: the width of the thick line of the sheet.
pub fn ink(strokes: &[Stroke], look: &Look, thick: f64) -> Ink {
    let mut out = Ink::default();
    let mut loose = Vec::new();
    // A short thick stroke across the end of a thin line is the tick of an arrow, as some sheets draw them, and no edge.
    let ends: Vec<P2> = strokes
        .iter()
        .filter(|s| s.width < 0.8 * thick)
        .flat_map(|s| [s.path.at(0.0), s.path.at(1.0)])
        .collect();
    let tick = |path: &Path| {
        !path.is_round() && path.long() < TICK && ends.iter().any(|e| far(*e, path.at(0.5)) < 0.3)
    };
    for s in strokes.iter().filter(|s| in_view(look, &s.path, 2.0)) {
        if s.dash.is_empty() && s.width >= 0.8 * thick && !tick(&s.path) {
            out.thick.push(s.path);
            continue;
        }
        out.thin.push(s.path);
        match s.dash.len() {
            0 => loose.push(s.path),
            1 | 2 => out.dashed.push(s.path),
            _ => {}
        }
    }
    let (rows, gap) = rows(&loose);
    out.dashed.extend(rows);
    out.gap = gap;
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::Frame;
    use crate::given::Cut;
    use pdf2sc_sheet::Area;

    fn stroke(a: P2, b: P2, width: f64, dash: &[f64]) -> Stroke {
        Stroke {
            path: Path::Line { a, b },
            width,
            dash: dash.to_vec(),
        }
    }

    #[test]
    fn thick_is_outline_dashes_alike_are_hidden_and_a_centre_line_is_neither() {
        let look = Look {
            area: Area::of([0.0, 0.0, 100.0, 100.0]),
            frame: Frame::FRONT,
            scale: 1.0,
            cut: Cut::Plain,
        };
        let mut strokes = vec![
            stroke([0.0, 0.0], [100.0, 0.0], 1.2, &[]),
            stroke([0.0, 50.0], [100.0, 50.0], 0.5, &[4.0, 2.0]),
        ];
        strokes.push(stroke(
            [0.0, 60.0],
            [100.0, 60.0],
            0.5,
            &[10.0, 2.0, 2.0, 2.0],
        ));
        strokes.push(stroke([300.0, 0.0], [400.0, 0.0], 1.2, &[]));
        // Each dash a stroke: a hidden line at y = 70, and a centre line at y = 80.
        for i in 0..6 {
            strokes.push(stroke(
                [i as f64 * 6.0, 70.0],
                [i as f64 * 6.0 + 4.0, 70.0],
                0.5,
                &[],
            ));
            strokes.push(stroke(
                [i as f64 * 16.0, 80.0],
                [i as f64 * 16.0 + 10.0, 80.0],
                0.5,
                &[],
            ));
            strokes.push(stroke(
                [i as f64 * 16.0 + 12.0, 80.0],
                [i as f64 * 16.0 + 14.0, 80.0],
                0.5,
                &[],
            ));
        }
        let (thick, thinner) = thick_width(&strokes, &[look]);
        assert!((thick - 1.2).abs() < 1e-9 && thinner);
        let ink = ink(&strokes, &look, thick);
        assert_eq!(
            ink.thick.len(),
            1,
            "the thick line outside of the view is not its ink"
        );
        assert_eq!(ink.dashed.len(), 7, "{:?}", ink.dashed);
        assert!((ink.gap - 2.0).abs() < 1e-9);
        assert_eq!(ink.thin.len(), 2 + 18);
    }
}
