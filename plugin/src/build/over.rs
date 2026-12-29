//! The lines that the builder passes over: whole ones inside of a view, in another width than its edges, that are not
//! the lines of a size. They are counted and told before and after the part is built.
//! Provenance: original code; the distances are those of our own drawings (tools/roundtrip/sheet.py).

use super::look_thread::Threaded;
use super::one_width::LOOSE;
use super::page::{Arc, Group, Line, P, View, circle, dist, near, outlines};
use super::turned::aslant;
use super::{Given, Res};
use crate::file::Kind;

/// Points: how long an arrow is, and how far an extension line goes on behind the dimension line.
const ARROW: f64 = 10.0;
/// Shorter lines and smaller rounds than these are arrows and letters; in a small view they are a share of it.
const SHORT: f64 = 6.0;
const SHARE: f64 = 0.2;
/// More slanted lines than this in a view of a plate or a block are the hatching of a section.
pub const HATCH: usize = 4;

/// How far a place is from a line, and from the nearer one of its ends.
fn from_line(p: P, (a, b): Line) -> (f64, f64) {
    let long = dist(a, b).max(1e-9);
    let [u, v] = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
    let along = ((p[0] - a[0]) * u + (p[1] - a[1]) * v).clamp(0.0, long);
    let foot = [a[0] + along * u, a[1] + along * v];
    (dist(p, foot), dist(p, a).min(dist(p, b)))
}

/// Whether a line is drawn for this size: its dimension line, whole or in pieces, one of its extension lines, or its
/// leader. That it only lies in line with a mark says nothing.
pub fn drawn_for(s: &Given, line: Line) -> bool {
    if let (Kind::Angle, &[corner, p, q]) = (s.kind, s.points.as_slice()) {
        // Its two sides run from the corner to behind its round line.
        let on = |e: P| {
            let far = |p: P| [2.0 * p[0] - corner[0], 2.0 * p[1] - corner[1]];
            from_line(e, (corner, far(p)))
                .0
                .min(from_line(e, (corner, far(q))).0)
                < 1.0
        };
        if on(line.0) && on(line.1) {
            return true;
        }
    }
    if let (Kind::Length, &[p, q]) = (s.kind, s.points.as_slice()) {
        let k = usize::from(near(p[1], q[1], 0.3));
        let level = near(line.0[k], p[k], 1.0) && near(line.1[k], p[k], 1.0);
        let off = [line.0, line.1].map(|e| from_line(e, (p, q)).0);
        // Between the two marks; or behind one of them, with an arrow that points inward.
        if level && (off[0].max(off[1]) < 1.0 || off[0].min(off[1]) < ARROW) {
            return true;
        }
    }
    s.points.iter().any(|p| {
        let (off, end) = from_line(*p, line);
        off < 1.0 && end < ARROW
    })
}

/// Whether an arc goes on along the round that this size stands at, to its arrow; or is the round line of an angle.
pub fn goes_on(s: &Given, c: &Arc) -> bool {
    if let (Kind::Angle, &[corner, p, _]) = (s.kind, s.points.as_slice()) {
        return dist(corner, c.centre) < 1.0 && near(dist(corner, p), c.radius, 1.0);
    }
    s.kind == Kind::Radius
        && !c.whole()
        && circle(&s.points)
            .is_some_and(|(at, r)| dist(at, c.centre) < 1.0 && near(r, c.radius, 1.0))
}

/// Whether an arc is the outside of a thread, which is drawn thin around its hole; or a line its leader.
fn round_thread(t: &Threaded, c: &Arc) -> bool {
    dist(t.middle, c.centre) < 1.0 && t.drawn - 0.6 < c.radius && c.radius < t.outside + 0.6
}

pub fn leads_to_thread(t: &Threaded, (a, b): Line) -> bool {
    let at =
        |p: P, q: P| dist(t.middle, p) < t.outside + 1.0 && dist(t.middle, q) > 3.0 * t.outside;
    at(a, b) || at(b, a)
}

/// How many lines and rounds inside of a view are in another width than its edges, which have this `width`, and are drawn for no
/// size and no thread. `hatched`: the view is a section, and its slanted lines are none of the part.
pub fn other_lines(
    (groups, width): (&[Group], f64),
    v: &View,
    sizes: &[Given],
    threads: &[&Threaded],
    hatched: bool,
) -> usize {
    let others = || groups.iter().filter(|g| !g.dash && g.width != width);
    let [wide, high] = v.size();
    let short = SHORT.min(SHARE * wide.min(high));
    let counts = |l: &&Line| {
        let (a, b) = **l;
        // The same edge once more.
        let on = |edge: &Line| from_line(a, *edge).0 < 0.3 && from_line(b, *edge).0 < 0.3;
        v.holds(&a)
            && v.holds(&b)
            && dist(a, b) > short
            && !(hatched && aslant(l))
            && !v.lines.iter().any(on)
            && !sizes.iter().any(|s| drawn_for(s, **l))
            && !threads.iter().any(|t| leads_to_thread(t, **l))
    };
    let inside = |c: &&Arc| {
        let all = || c.extremes().iter().all(|p| v.holds(p));
        c.radius > short / 2.0
            && (v.holds(&c.centre) || all())
            && !sizes.iter().any(|s| goes_on(s, c))
            && !threads.iter().any(|t| round_thread(t, c))
    };
    let lines = others().flat_map(|g| &g.lines).filter(counts).count();
    lines + others().flat_map(|g| &g.arcs).filter(inside).count()
}

/// What the view of the face of a flat plate shows dashed, in words: no such plate has anything behind its face.
pub fn hidden_in_face(v: &View, threads: &[Threaded]) -> Option<String> {
    let seen = |(a, b): &&Line| {
        let on = |edge: &Line| from_line(*a, *edge).0 < 0.3 && from_line(*b, *edge).0 < 0.3;
        v.lines.iter().any(on)
    };
    let again = |c: &&Arc| {
        let one = |o: &Arc| dist(o.centre, c.centre) < 1.0 && near(o.radius, c.radius, 0.3);
        v.arcs.iter().any(one) || threads.iter().any(|t| round_thread(t, c))
    };
    let lines = v.dashed.iter().filter(|l| !seen(l)).count();
    let many = lines + v.dashed_arcs.iter().filter(|c| !again(c)).count();
    let what = if many == 1 { "line" } else { "lines" };
    (many > 0).then(|| {
        format!(
            "{many} dashed {what} inside of {}, though you said that it is one flat plate (if something is cut from behind there, this is not the whole part)",
            v.called()
        )
    })
}

/// In words, one text for each view that has such lines. `cut`: the view that is a section; its hatching is no line of
/// the part.
pub fn passed_over(
    groups: &[Group],
    sizes: &[Given],
    views: &[View],
    threads: &[Threaded],
    cut: Option<usize>,
) -> Res<Vec<String>> {
    let width = outlines(groups, sizes)?.width;
    let what = if groups.iter().any(|g| !g.dash && g.width == LOOSE) {
        "apart from its closed outlines"
    } else {
        "in another width than its edges"
    };
    let mut out = Vec::new();
    for (i, v) in views.iter().enumerate() {
        let its: Vec<&Threaded> = threads.iter().filter(|t| t.view == i).collect();
        let hatched = cut == Some(i);
        let (many, if_so) = match other_lines((groups, width), v, sizes, &its, hatched) {
            0 => continue,
            1 => ("1 line".to_string(), "it is an edge"),
            n => (format!("{n} lines"), "they are edges"),
        };
        out.push(format!(
            "{many} inside of {}, {what} (if {if_so}, this is not the whole part)",
            v.called()
        ));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_arc_belongs_to_a_radius_only_on_its_own_round() {
        let size = |kind| Given {
            value: 10.0,
            points: vec![[110.0, 100.0], [100.0, 110.0], [90.0, 100.0]],
            ..Given::new(0, kind)
        };
        let arc = |x: f64, radius: f64, sweep: f64| Arc {
            centre: [x, 100.0],
            radius,
            from: 0.0,
            sweep,
            id: 0,
            other: None,
        };
        let radius = size(Kind::Radius);
        assert!(goes_on(&radius, &arc(100.0, 10.0, 1.0)));
        assert!(!goes_on(&radius, &arc(100.0, 14.0, 1.0)), "beside it");
        assert!(!goes_on(&radius, &arc(105.0, 10.0, 1.0)), "another middle");
        assert!(!goes_on(&radius, &arc(100.0, 10.0, 7.0)), "a whole circle");
        assert!(!goes_on(&size(Kind::Diameter), &arc(100.0, 10.0, 1.0)));
    }
}
