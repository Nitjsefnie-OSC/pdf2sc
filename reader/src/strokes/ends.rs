//! Where a dashed line ends whose pattern runs out in a gap (#581): at the edge behind this gap. A file with a dash pattern has it so long.
//! Provenance: original code; plane geometry.

use super::kinds::is_even;
use super::{BESIDE, Joined, THINNER, is_along};
use crate::Page;
use crate::one_pen::{AT, Line, cross, minus, off, way_of};
use crate::pen::Pen;
use crate::shapes::Point;

/// How far a dashed line goes on behind its end `end`: its pattern can run out in a gap, and then it goes on to the line behind this gap.
/// `to`: the lines at which a hidden line can end. Not at all when it stands on one of them already.
fn goes_on(end: Point, way: Point, gap: f64, to: &[Line]) -> f64 {
    let far = |line: &Line| {
        if off(end, *line) < AT {
            return Some(0.0);
        }
        let across = cross(way, way_of(*line));
        let far = cross(minus(line[0], end), way_of(*line)) / across;
        let on = [0, 1].map(|k| end[k] + far * way[k]);
        let is_met = across.abs() > 0.1 && far > 0.0 && (far < gap || is_even(far, gap));
        (is_met && off(on, *line) < AT).then_some(far)
    };
    to.iter()
        .filter_map(far)
        .min_by(f64::total_cmp)
        .unwrap_or(0.0)
}

/// A line that goes on by so much at both ends.
fn longer([a, b]: Line, by: [f64; 2]) -> Line {
    let way = way_of([a, b]);
    let at = |p: Point, by: f64| [0, 1].map(|k| p[k] + by * way[k]);
    [at(a, -by[0]), at(b, by[1])]
}

/// Dashed lines whose pattern runs out in a gap are made as long as they are: to the outline, or to another dashed line.
pub fn run_to_edges(page: &Page, rows: &mut [Joined]) {
    let hidden = rows.iter().filter(|r| r.dash == "dash");
    let hidden: Vec<Line> = hidden.map(|r| longer(r.line, [r.gap; 2])).collect();
    for row in rows.iter_mut().filter(|r| r.dash == "dash") {
        let is_heavy = |pen: &Option<Pen>| {
            pen.as_ref()
                .is_some_and(|p| p.dash == "none" && row.width < THINNER * p.width)
        };
        let outline = page.lines.iter().filter(|(_, pen)| is_heavy(pen));
        let to: Vec<Line> = outline
            .map(|(line, _)| *line)
            .chain(hidden.iter().copied())
            .filter(|line| !is_along(*line, row.line, BESIDE))
            .collect();
        let [a, b] = row.line;
        let way = way_of(row.line);
        let by = [
            goes_on(a, way.map(|v| -v), row.gap, &to),
            goes_on(b, way, row.gap, &to),
        ];
        row.line = longer(row.line, by);
    }
}
