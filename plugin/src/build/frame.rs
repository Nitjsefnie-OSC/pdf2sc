//! What is as wide as the outlines and belongs to the sheet, not to the part (#62): its frame, what lies outside of it or
//! touches it, such as the title block, and lines that enclose nothing, such as centering marks. It is counted and told.
//! Provenance: original code; plane geometry.

use super::page::{Arc, Group, Line, P, TOUCH, bounds, dist, near};
use super::{Given, measured};

/// How far from the edge of the page the frame is, and how much of its side a line of it covers, as shares.
const EDGE: f64 = 0.15;
const LONG: f64 = 0.8;
/// How wide a box is that is taken for the frame wherever it begins and ends, as a share of the page.
const WIDE: f64 = 0.9;

/// How many lines and arcs are taken for no part of a view.
#[derive(Default, Debug, PartialEq, Clone, Copy)]
pub struct Left {
    pub frame: usize,
    pub single: usize,
    pub small: usize,
}

impl Left {
    /// In words, one text for each kind.
    pub fn told(&self) -> Vec<String> {
        let line = |n: usize| format!("{n} {}", if n == 1 { "line" } else { "lines" });
        let mut out = Vec::new();
        if self.frame > 0 {
            let what = "of the sheet (its frame, what lies outside of it or touches it)";
            out.push(format!("{} {what}", line(self.frame)));
        }
        if self.single > 0 {
            let what = "that enclose nothing, such as centering marks";
            out.push(format!("{} {what}", line(self.single)));
        }
        if self.small > 0 {
            let what = "in small marks beside the views, such as the ends of a section line";
            out.push(format!("{} {what}", line(self.small)));
        }
        out
    }
}

/// The frame as [left, top, right, bottom], when lines run along all four edges of the page.
fn at_the_edges(groups: &[Group], page: [f64; 4]) -> Option<[f64; 4]> {
    let mut out = [0.0; 4];
    for (side, at) in out.iter_mut().enumerate() {
        let k = side % 2;
        let (low, high) = (page[k], page[k + 2]);
        let whole = page[3 - k] - page[1 - k];
        let inward = |v: f64| if side < 2 { v - low } else { high - v };
        let mut lines: Vec<(f64, f64)> = groups
            .iter()
            .filter(|g| !g.dash)
            .flat_map(|g| &g.lines)
            .filter(|(a, b)| near(a[k], b[k], 0.05) && inward(a[k]) < EDGE * (high - low))
            .map(|(a, b)| (inward(a[k]), dist(*a, *b)))
            .collect();
        lines.sort_by(|a, b| a.0.total_cmp(&b.0));
        // Of a double frame the inner one.
        let mut runs = lines.chunk_by(|a, b| b.0 - a.0 < TOUCH);
        let long = |run: &&[(f64, f64)]| run.iter().map(|l| l.1).sum::<f64>() > LONG * whole;
        let in_from = runs.rfind(long)?.last()?.0;
        *at = if side < 2 {
            low + in_from
        } else {
            high - in_from
        };
    }
    Some(out)
}

/// A box that is as wide as the page and goes over half of its height or more: the frame of a sheet with room for something
/// else above or below it.
fn wide_box(groups: &[Group], page: [f64; 4]) -> Option<[f64; 4]> {
    let whole = [page[2] - page[0], page[3] - page[1]];
    let lines = || groups.iter().filter(|g| !g.dash).flat_map(|g| &g.lines);
    let level = |k: usize| lines().filter(move |(a, b)| near(a[k], b[k], 0.05));
    let across = level(1).map(|(a, b)| (a[1], a[0].min(b[0]), a[0].max(b[0])));
    let across: Vec<_> = across.filter(|l| l.2 - l.1 > WIDE * whole[0]).collect();
    let mut found: Vec<[f64; 4]> = Vec::new();
    for (a, b) in level(0) {
        let (x, y0, y1) = (a[0], a[1].min(b[1]), a[1].max(b[1]));
        let ends = |y: f64| {
            across
                .iter()
                .find(|l| near(l.0, y, TOUCH) && near(l.1, x, TOUCH))
        };
        if let (Some(up), Some(down)) = (ends(y0), ends(y1)) {
            let right = |(a, b): &Line| {
                let y = [a[1].min(b[1]), a[1].max(b[1])];
                near(a[0], up.2, TOUCH) && near(y[0], y0, TOUCH) && near(y[1], y1, TOUCH)
            };
            if y1 - y0 > whole[1] / 2.0 && near(up.2, down.2, TOUCH) && level(0).any(right) {
                found.push([x, y0, up.2, y1]);
            }
        }
    }
    found.into_iter().max_by(|a, b| a[0].total_cmp(&b[0]))
}

/// The frame of the sheet. Every mark of a size is inside of it: a part that fills its sheet has its sizes outside.
fn frame(groups: &[Group], sizes: &[Given], page: [f64; 4]) -> Option<[f64; 4]> {
    let marks = || sizes.iter().flat_map(|s| &s.points);
    let holds =
        |f: &[f64; 4]| marks().all(|p| (0..2).all(|k| f[k] + 1.0 < p[k] && p[k] < f[k + 2] - 1.0));
    let wide = || wide_box(groups, page).filter(|_| marks().next().is_some());
    at_the_edges(groups, page)
        .filter(holds)
        .or_else(|| wide().filter(holds))
}

/// How far a place is from a line with two ends.
pub fn from_line(p: P, (a, b): Line) -> f64 {
    let way = [b[0] - a[0], b[1] - a[1]];
    let square = (way[0] * way[0] + way[1] * way[1]).max(1e-12);
    let t = ((p[0] - a[0]) * way[0] + (p[1] - a[1]) * way[1]) / square;
    let t = t.clamp(0.0, 1.0);
    dist(p, [a[0] + way[0] * t, a[1] + way[1] * t])
}

fn meet(one: Line, other: Line) -> bool {
    let side = |p: P, (a, b): Line| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    let apart = |l: Line, m: Line| side(l.0, m) * side(l.1, m) < 0.0;
    let close = |l: Line, m: Line| from_line(l.0, m) < TOUCH || from_line(l.1, m) < TOUCH;
    close(one, other) || close(other, one) || apart(one, other) && apart(other, one)
}

/// The outlines without what belongs to the frame of the sheet, and what that is.
pub fn without_frame(
    outline: &Group,
    groups: &[Group],
    sizes: &[Given],
    page: [f64; 4],
) -> (Group, Group) {
    let part = |mine: &dyn Fn(usize) -> bool| {
        let n = outline.lines.len();
        let lines = (0..n).filter(|i| mine(*i)).map(|i| outline.lines[i]);
        let arcs = (0..outline.arcs.len()).filter(|i| mine(n + i));
        Group {
            lines: lines.collect(),
            arcs: arcs.map(|i| outline.arcs[i]).collect(),
            ..*outline
        }
    };
    let Some(frame) = frame(groups, sizes, page) else {
        return (outline.clone(), part(&|_| false));
    };
    let straight = outline.lines.iter().map(|l| vec![*l]);
    let all: Vec<Vec<Line>> = straight
        .chain(outline.arcs.iter().map(Arc::pieces))
        .collect();
    let boxes: Vec<[f64; 4]> = all
        .iter()
        .map(|lines| bounds(&lines.iter().flat_map(|l| [l.0, l.1]).collect::<Vec<P>>()))
        .collect();
    let outside = |b: &[f64; 4]| {
        (0..2).any(|k| b[k] < frame[k] + TOUCH) || (2..4).any(|k| b[k] > frame[k] - TOUCH)
    };
    let mut gone: Vec<bool> = boxes.iter().map(outside).collect();
    let mut next: Vec<usize> = (0..all.len()).filter(|i| gone[*i]).collect();
    while let Some(i) = next.pop() {
        let (a, mine) = (boxes[i], &all[i]);
        for k in 0..all.len() {
            let b = boxes[k];
            if gone[k] || (0..2).any(|j| a[j] - TOUCH > b[j + 2] || b[j] - TOUCH > a[j + 2]) {
                continue;
            }
            if mine.iter().any(|l| all[k].iter().any(|m| meet(*l, *m))) {
                gone[k] = true;
                next.push(k);
            }
        }
    }
    (part(&|i| !gone[i]), part(&|i| gone[i]))
}

/// Whether all lines go in one direction, so that they enclose nothing.
pub fn encloses_nothing(lines: &[Line], arcs: &[Arc]) -> bool {
    let way = |(a, b): &Line| {
        let long = dist(*a, *b).max(1e-9);
        [(b[0] - a[0]) / long, (b[1] - a[1]) / long]
    };
    let mut ways = lines.iter().filter(|(a, b)| dist(*a, *b) > 0.05).map(way);
    let Some(first) = ways.next() else {
        return arcs.is_empty();
    };
    arcs.is_empty() && ways.all(|w| (first[0] * w[1] - first[1] * w[0]).abs() < 0.01)
}

/// Where on the sheet something stands, and how large it is.
pub fn place(b: [f64; 4], page: [f64; 4]) -> String {
    let third = |k: usize| {
        let share = ((b[k] + b[k + 2]) / 2.0 - page[k]) / (page[k + 2] - page[k]);
        (share * 3.0).clamp(0.0, 2.0) as usize
    };
    let (x, y) = (third(0), third(1));
    let at = match (["left", "", "right"][x], ["upper", "", "lower"][y]) {
        ("", "") => "in the middle".into(),
        ("", up) => format!("in the {up} middle"),
        (side, "") => format!("at the {side}"),
        (side, up) => format!("in the {up} {side}"),
    };
    let [wide, high] = [b[2] - b[0], b[3] - b[1]].map(measured);
    format!("{at}, {wide} wide and {high} high")
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: [f64; 4] = [0.0, 0.0, 800.0, 600.0];

    fn sheet(lines: &[[f64; 4]]) -> Group {
        let line = |l: &[f64; 4]| ([l[0], l[1]], [l[2], l[3]]);
        Group {
            width: 1.4,
            lines: lines.iter().map(line).collect(),
            ..Group::default()
        }
    }

    const FRAME: [[f64; 4]; 5] = [
        // The upper side in two pieces, as a mark in its middle leaves it.
        [20.0, 20.0, 400.0, 20.0],
        [400.0, 20.0, 780.0, 20.0],
        [780.0, 20.0, 780.0, 580.0],
        [780.0, 580.0, 20.0, 580.0],
        [20.0, 580.0, 20.0, 20.0],
    ];

    #[test]
    fn a_frame_takes_with_it_what_touches_it_and_nothing_else() {
        let more = [
            [400.0, 5.0, 400.0, 40.0],    // a centering mark across it
            [600.0, 580.0, 600.0, 500.0], // the title block, which stands on it
            [600.0, 500.0, 780.0, 500.0], // and goes on from there
            [690.0, 500.0, 690.0, 580.0], // a cell of it
            [100.0, 5.0, 110.0, 5.0],     // outside of it
            [100.0, 100.0, 300.0, 100.0], // the part
            [610.0, 100.0, 610.0, 499.0], // near the title block, but not at it
        ];
        let all = sheet(&[&FRAME[..], &more[..]].concat());
        let (left, gone) = without_frame(&all, std::slice::from_ref(&all), &[], PAGE);
        assert_eq!(gone.lines.len(), 10);
        assert_eq!(left.lines.len(), 2);
    }

    #[test]
    fn a_page_without_a_whole_frame_loses_nothing() {
        let all = sheet(&FRAME[1..]);
        let (left, gone) = without_frame(&all, std::slice::from_ref(&all), &[], PAGE);
        assert_eq!((left.lines.len(), gone.lines.len()), (4, 0));
    }

    #[test]
    fn lines_in_one_direction_enclose_nothing() {
        let one = ([400.0, 14.0], [400.0, 41.0]);
        let beside = ([402.0, 41.0], [402.0, 10.0]);
        let across = ([400.0, 41.0], [402.0, 41.0]);
        assert!(encloses_nothing(&[one], &[]));
        assert!(encloses_nothing(&[one, beside], &[]));
        assert!(!encloses_nothing(&[one, beside, across], &[]));
    }
}
