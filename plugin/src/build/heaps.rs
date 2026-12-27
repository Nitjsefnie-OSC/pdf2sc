//! Lines that belong together, and what stands beside the views (#78): nothing that may be a view of the part is left out in
//! silence. What lines up with a view is one, however small it is; a closed shape that nobody can place is a question.
//! Provenance: original code; plane geometry.

use super::frame::{Left, encloses_nothing, from_line, place};
use super::page::{Arc, Group, Line, P, TOUCH, View, bounds, dist, near};
use super::{Res, stop};

/// Points: marks of a section line and the like are smaller. So can a view be.
const SMALL: f64 = 20.0;
/// A share of the page: as wide as the frame of the sheet.
const WIDE: f64 = 0.9;

type Bounds = [f64; 4];

/// Lines and arcs whose boxes touch each other.
pub struct Heap {
    pub bounds: Bounds,
    pub lines: Vec<Line>,
    pub arcs: Vec<Arc>,
}

/// Whether two boxes begin and end at the same places along the paper's x or y, one beside the other.
fn line_up(a: &Bounds, b: &Bounds) -> bool {
    let same = |k: usize| near(a[k], b[k], 1.0) && near(a[k + 2], b[k + 2], 1.0);
    let beside = |k: usize| a[k + 2] < b[k] || b[k + 2] < a[k];
    (0..2).any(|k| same(k) && beside(1 - k))
}

pub fn heaps(group: &Group) -> Vec<Heap> {
    let lines = group.lines.iter().map(|l| Heap {
        bounds: bounds(&[l.0, l.1]),
        lines: vec![*l],
        arcs: Vec::new(),
    });
    let arcs = group.arcs.iter().map(|c| Heap {
        bounds: bounds(&c.extremes()),
        lines: Vec::new(),
        arcs: vec![*c],
    });
    let touch =
        |a: &Bounds, b: &Bounds| (0..2).all(|k| a[k] - 1.0 < b[k + 2] && b[k] - 1.0 < a[k + 2]);
    let mut out: Vec<Heap> = Vec::new();
    for mut mine in lines.chain(arcs) {
        while let Some(i) = out.iter().position(|h| touch(&h.bounds, &mine.bounds)) {
            let mut other = out.remove(i);
            let (a, b) = (mine.bounds, other.bounds);
            mine.bounds = [
                a[0].min(b[0]),
                a[1].min(b[1]),
                a[2].max(b[2]),
                a[3].max(b[3]),
            ];
            mine.lines.append(&mut other.lines);
            mine.arcs.append(&mut other.arcs);
        }
        out.push(mine);
    }
    out
}

impl Heap {
    fn size(&self) -> f64 {
        let b = self.bounds;
        (b[2] - b[0]).max(b[3] - b[1])
    }

    fn many(&self) -> usize {
        self.lines.len() + self.arcs.len()
    }

    /// Whether each end meets something else, as in the outline of a view. An arrow or a letter has loose ends.
    fn closed(&self) -> bool {
        let straight = self.lines.iter().map(|l| (vec![*l], [l.0, l.1]));
        let round = self.arcs.iter().filter(|c| !c.whole());
        let all: Vec<(Vec<Line>, [P; 2])> = straight
            .chain(round.map(|c| (c.pieces(), c.ends())))
            .collect();
        let met = |i: usize, p: P| {
            let others = all.iter().enumerate().filter(|(k, _)| *k != i);
            let mut pieces = others.flat_map(|(_, other)| &other.0);
            pieces.any(|l| from_line(p, *l) < TOUCH)
        };
        (0..all.len()).all(|i| all[i].1.iter().all(|p| met(i, *p)))
    }
}

/// The heaps that are views; what the others are is counted in `left`, or it is a question.
pub fn views_among(all: Vec<Heap>, page: Bounds, left: &mut Left) -> Res<Vec<Heap>> {
    let (nothing, shapes): (Vec<Heap>, Vec<Heap>) = all
        .into_iter()
        .partition(|h| encloses_nothing(&h.lines, &h.arcs));
    left.single += nothing.iter().map(Heap::many).sum::<usize>();
    let wide = |h: &&Heap| h.bounds[2] - h.bounds[0] >= WIDE * (page[2] - page[0]);
    if let Some(h) = shapes.iter().find(wide) {
        return Err(stop("a shape as wide as the page", &place(h.bounds, page)));
    }
    let (mut views, small): (Vec<Heap>, Vec<Heap>) =
        shapes.into_iter().partition(|h| h.size() > SMALL);
    let large: Vec<Bounds> = views.iter().map(|h| h.bounds).collect();
    for h in small {
        // Where all is small there is no large view to line up with, and each closed shape is a view.
        if large.iter().any(|b| line_up(b, &h.bounds)) || large.is_empty() && h.closed() {
            views.push(h);
        } else if h.closed() {
            let at = place(h.bounds, page);
            return Err(stop("a small shape that lines up with no view", &at));
        } else {
            left.small += h.many();
        }
    }
    Ok(views)
}

fn root(of: &[usize], mut i: usize) -> usize {
    while of[i] != i {
        i = of[i];
    }
    i
}

/// The boxes of the shapes that close by themselves: lines and arcs that go on from end to end until they are back, and whole
/// circles. The lines of a size do not: they cross each other, and their ends are loose.
fn closed_shapes(group: &Group) -> Vec<Bounds> {
    let long = group.lines.iter().filter(|(a, b)| dist(*a, *b) > 0.05);
    let mut items: Vec<([P; 2], Vec<P>)> = long.map(|&(a, b)| ([a, b], vec![a, b])).collect();
    let (whole, open): (Vec<&Arc>, Vec<&Arc>) = group.arcs.iter().partition(|c| c.whole());
    items.extend(open.iter().map(|c| (c.ends(), c.extremes())));
    // The ends from left to right, so that each one is compared only with those close to it.
    let mut ends: Vec<(P, usize)> = Vec::new();
    for (i, (both, _)) in items.iter().enumerate() {
        ends.extend(both.map(|p| (p, i)));
    }
    ends.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]));
    let mut of: Vec<usize> = (0..items.len()).collect();
    let mut met = vec![false; ends.len()];
    for i in 0..ends.len() {
        let (p, one) = ends[i];
        for k in i + 1..ends.len() {
            let (q, other) = ends[k];
            if q[0] - p[0] > TOUCH {
                break;
            }
            if one != other && dist(p, q) < TOUCH {
                (met[i], met[k]) = (true, true);
                let (a, b) = (root(&of, one), root(&of, other));
                of[a.max(b)] = a.min(b);
            }
        }
    }
    let mut spots: Vec<Vec<P>> = vec![Vec::new(); items.len()];
    for (i, (_, all)) in items.iter().enumerate() {
        spots[root(&of, i)].extend(all);
    }
    for ((_, i), met) in ends.iter().zip(met) {
        if !met {
            spots[root(&of, *i)].clear();
        }
    }
    let mut out: Vec<Bounds> = spots
        .iter()
        .filter(|all| !all.is_empty())
        .map(|all| bounds(all))
        .collect();
    out.extend(whole.iter().map(|c| bounds(&c.extremes())));
    out.retain(|b| (0..2).all(|k| b[k + 2] - b[k] > TOUCH));
    out
}

/// A view that is drawn in another kind of line than the others, or that hangs on the frame of the sheet, is none for the
/// builder: that is a question. `gone`: the lines that were taken for the frame.
pub fn no_other_view(
    groups: &[Group],
    outline: &Group,
    gone: &Group,
    views: &[View],
    page: Bounds,
) -> Res<()> {
    let kind = |g: &Group| (g.width, g.dash, g.chain);
    let others = groups.iter().filter(|g| kind(g) != kind(outline));
    let others = others.map(|g| ("a view in another kind of line", g));
    let frame = ("a view that touches the frame of the sheet", gone);
    for (rule, group) in others.chain([frame]) {
        let view = |b: &Bounds| {
            // What lies inside of a view is looked at with that view.
            let has = |v: &View| v.holds(&[b[0], b[1]]) && v.holds(&[b[2], b[3]]);
            let beside = |v: &View| line_up(&[v.x0, v.y0, v.x1, v.y1], b);
            views.iter().any(beside) && !views.iter().any(has)
        };
        if let Some(b) = closed_shapes(group).into_iter().find(view) {
            return Err(stop(rule, &place(b, page)));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(lines: &[[f64; 4]]) -> Group {
        Group {
            lines: lines.iter().map(|l| ([l[0], l[1]], [l[2], l[3]])).collect(),
            ..Group::default()
        }
    }

    #[test]
    fn the_lines_of_a_size_are_no_closed_shape_and_an_outline_is_one() {
        // Two rows of sizes between the same two extension lines, which go on behind them.
        let sizes = [
            [0.0, 0.0, 0.0, 50.0],
            [90.0, 0.0, 90.0, 50.0],
            [0.0, 20.0, 40.0, 20.0],
            [40.0, 20.0, 90.0, 20.0],
            [0.0, 44.0, 90.0, 44.0],
        ];
        assert!(closed_shapes(&group(&sizes)).is_empty());
        let roof = [
            [0.0, 0.0, 9.0, 0.0],
            [9.0, 0.0, 0.0, 9.0],
            [0.0, 9.0, 0.0, 0.0],
        ];
        assert_eq!(closed_shapes(&group(&roof)), [[0.0, 0.0, 9.0, 9.0]]);
    }

    #[test]
    fn a_letter_and_an_arrow_are_not_closed() {
        let heap = |lines: &[[f64; 4]]| heaps(&group(lines)).remove(0);
        let letter = [[0.0, 0.0, 8.0, 0.0], [4.0, 0.0, 4.0, 9.0]];
        assert!(!heap(&letter).closed());
        let arrow = [[0.0, 0.0, 8.0, 0.0], [0.0, 0.0, 0.0, 9.0]];
        assert!(!heap(&arrow).closed());
        let roof = [
            [0.0, 0.0, 8.0, 0.0],
            [8.0, 0.0, 4.0, 9.0],
            [4.0, 9.0, 0.0, 0.0],
        ];
        assert!(heap(&roof).closed());
    }
}
