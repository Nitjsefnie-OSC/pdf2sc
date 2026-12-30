//! Where the sides of two bodies meet: lines along a common axis where their outlines cross, and whether two bodies whose
//! axes differ meet in a curve that is no line and no circle. A part of `curves`, which says how it is used.
//! Provenance: original code; school geometry.

use crate::curves::Curve;
use crate::geo::{FULL, P2, V3, circles, lift, on_arc, ray_circle};
use crate::outline::Edge;
use crate::solid::Made;

fn upright(axis: usize, p: P2, from: f64, to: f64) -> Curve {
    Curve::Line {
        a: lift(axis, p, from),
        b: lift(axis, p, to),
    }
}

/// The outline of a body across its axis; a round is one arc all around. True: it is a cone, whose outline is not one.
fn across_it(made: &Made, tiny: f64) -> (Vec<Edge>, bool) {
    match made {
        Made::Pushed { outline, .. } => (outline.edges.clone(), false),
        Made::Round { at, r, .. } => (
            vec![Edge::Arc {
                c: *at,
                r: r[0].max(r[1]),
                from: 0.0,
                sweep: FULL,
            }],
            (r[0] - r[1]).abs() > tiny,
        ),
    }
}

/// Where the sides of two bodies along the same axis cross: lines along that axis. True: one is a cone, and they cross.
pub fn sides_meet(one: &Made, other: &Made, tiny: f64, push: &mut impl FnMut(Curve)) -> bool {
    let (low, high) = (
        one.ends().0.max(other.ends().0),
        one.ends().1.min(other.ends().1),
    );
    if high - low <= tiny {
        return false;
    }
    let ((ea, cone_a), (eb, cone_b)) = (across_it(one, tiny), across_it(other, tiny));
    let mut any = false;
    for a in &ea {
        for b in &eb {
            for p in meet(a, b) {
                any = true;
                push(upright(one.axis(), p, low, high));
            }
        }
    }
    any && (cone_a || cone_b)
}

/// Where two edges in one plane cross.
pub fn meet(one: &Edge, other: &Edge) -> Vec<P2> {
    let on = |edge: &Edge, p: P2| match *edge {
        Edge::Line { .. } => true,
        Edge::Arc { c, from, sweep, .. } => {
            on_arc((p[1] - c[1]).atan2(p[0] - c[0]), from, sweep, 1e-9)
        }
    };
    let found: Vec<P2> = match (one, other) {
        (&Edge::Line { a, b }, &Edge::Line { a: c, b: d }) => {
            let (e, f) = ([b[0] - a[0], b[1] - a[1]], [d[0] - c[0], d[1] - c[1]]);
            let turn = e[0] * f[1] - e[1] * f[0];
            if turn.abs() < 1e-14 {
                return Vec::new();
            }
            let (u, v) = (c[0] - a[0], c[1] - a[1]);
            let (s, t) = ((u * f[1] - v * f[0]) / turn, (u * e[1] - v * e[0]) / turn);
            let fits = |x: f64| (-1e-12..=1.0 + 1e-12).contains(&x);
            if fits(s) && fits(t) {
                vec![[a[0] + s * e[0], a[1] + s * e[1]]]
            } else {
                Vec::new()
            }
        }
        (&Edge::Line { a, b }, &Edge::Arc { c, r, .. })
        | (&Edge::Arc { c, r, .. }, &Edge::Line { a, b }) => {
            let w = [b[0] - a[0], b[1] - a[1]];
            ray_circle(a, w, c, r)
                .into_iter()
                .filter(|t| (-1e-12..=1.0 + 1e-12).contains(t))
                .map(|t| [a[0] + t * w[0], a[1] + t * w[1]])
                .collect()
        }
        (&Edge::Arc { c, r, .. }, &Edge::Arc { c: d, r: q, .. }) => circles(c, r, d, q),
    };
    found
        .into_iter()
        .filter(|p| on(one, *p) && on(other, *p))
        .collect()
}

/// The boxes around what of a body is no plane along the axes of the room: a round, an arc, a line aslant.
pub fn odd(made: &Made, tiny: f64) -> Vec<(V3, V3)> {
    let axis = made.axis();
    let (from, to) = made.ends();
    match made {
        Made::Round { .. } => vec![made.reach()],
        Made::Pushed { outline, .. } => outline
            .edges
            .iter()
            .filter(|e| match **e {
                Edge::Line { a, b } => (a[0] - b[0]).abs() > tiny && (a[1] - b[1]).abs() > tiny,
                Edge::Arc { .. } => true,
            })
            .map(|e| {
                let (low, high) = e.reach();
                (lift(axis, low, from), lift(axis, high, to))
            })
            .collect(),
    }
}

pub fn overlap(p: &(V3, V3), q: &(V3, V3), tiny: f64) -> bool {
    (0..3).all(|k| p.0[k] < q.1[k] - tiny && q.0[k] < p.1[k] - tiny)
}
