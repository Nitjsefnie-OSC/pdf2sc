//! Where a part can have a line: the edges of each body by itself, where the skins of two bodies meet, and where a round
//! turns away from the eye. More than there is: `draw` asks at each point whether the part has an edge there. Skins are met by
//! pairs, and only what gives a straight line or a circle is taken; another curve is refused, and the caller says so. That
//! idea is the one of plugin/importer/src/meet.rs (by its description; the code here is written anew).
//! Provenance: original code; school geometry.

use crate::geo::{FULL, P2, V3, across, circles, flat, lift, on_arc, ray_circle};
use crate::outline::Edge;
use crate::solid::{Made, Solid};

#[derive(Clone, Debug, PartialEq)]
pub enum Curve {
    Line {
        a: V3,
        b: V3,
    },
    /// Around `c`, in the plane across `axis`; the angle counts from the lower of the two other axes to the higher one.
    Ring {
        c: V3,
        axis: usize,
        r: f64,
        from: f64,
        sweep: f64,
    },
}

impl Curve {
    /// The point at the share `s` of its length, 0 to 1.
    pub fn at(&self, s: f64) -> V3 {
        match *self {
            Curve::Line { a, b } => [
                a[0] + s * (b[0] - a[0]),
                a[1] + s * (b[1] - a[1]),
                a[2] + s * (b[2] - a[2]),
            ],
            Curve::Ring {
                c,
                axis,
                r,
                from,
                sweep,
            } => {
                let (i, j) = across(axis);
                let mut p = c;
                p[i] += r * (from + s * sweep).cos();
                p[j] += r * (from + s * sweep).sin();
                p
            }
        }
    }

    /// The way it runs there, one long.
    pub fn along(&self, s: f64) -> V3 {
        match *self {
            Curve::Line { a, b } => crate::geo::unit(crate::geo::sub(b, a)),
            Curve::Ring {
                axis, from, sweep, ..
            } => {
                let (i, j) = across(axis);
                let mut w = [0.0; 3];
                w[i] = -(from + s * sweep).sin();
                w[j] = (from + s * sweep).cos();
                w
            }
        }
    }

    pub fn long(&self) -> f64 {
        match *self {
            Curve::Line { a, b } => crate::geo::long(crate::geo::sub(b, a)),
            Curve::Ring { r, sweep, .. } => r * sweep.abs(),
        }
    }
}

/// A curve that may be a line of the part; `of`: the body that it comes from; `turn`: a round turns away from the eye there.
#[derive(Clone, Debug, PartialEq)]
pub struct Cand {
    pub curve: Curve,
    pub of: usize,
    pub turn: bool,
}

fn lifted(axis: usize, edge: &Edge, h: f64) -> Curve {
    match *edge {
        Edge::Line { a, b } => Curve::Line {
            a: lift(axis, a, h),
            b: lift(axis, b, h),
        },
        Edge::Arc { c, r, from, sweep } => Curve::Ring {
            c: lift(axis, c, h),
            axis,
            r,
            from,
            sweep,
        },
    }
}

fn upright(axis: usize, p: P2, from: f64, to: f64) -> Curve {
    Curve::Line {
        a: lift(axis, p, from),
        b: lift(axis, p, to),
    }
}

/// The edges that the part can have from any side, and whether two skins meet in a curve that this check cannot draw.
pub fn edges(solid: &Solid) -> (Vec<Cand>, bool) {
    let tiny = solid.span() * 1e-9;
    let mut out = Vec::new();
    let mut cannot = false;
    let mut planes: Vec<(usize, f64)> = Vec::new();
    for (of, lump) in solid.lumps.iter().enumerate() {
        let mut push = |curve| {
            out.push(Cand {
                curve,
                of,
                turn: false,
            })
        };
        let axis = lump.made.axis();
        let (from, to) = lump.made.ends();
        planes.extend([(axis, from), (axis, to)]);
        match &lump.made {
            Made::Pushed { outline, .. } => {
                let (i, j) = across(axis);
                for edge in &outline.edges {
                    push(lifted(axis, edge, from));
                    push(lifted(axis, edge, to));
                    if let Edge::Line { a, b } = *edge {
                        if (a[0] - b[0]).abs() < tiny {
                            planes.push((i, a[0]));
                        }
                        if (a[1] - b[1]).abs() < tiny {
                            planes.push((j, a[1]));
                        }
                    }
                }
                for joint in &outline.joints {
                    push(upright(axis, *joint, from, to));
                }
            }
            Made::Round { at, r, .. } => {
                for (h, r) in [(from, r[0]), (to, r[1])] {
                    if r > tiny {
                        push(Curve::Ring {
                            c: lift(axis, *at, h),
                            axis,
                            r,
                            from: 0.0,
                            sweep: FULL,
                        });
                    }
                }
            }
        }
    }
    planes.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    planes.dedup_by(|a, b| a.0 == b.0 && (a.1 - b.1).abs() < tiny);
    for &(n, h) in &planes {
        for (of, lump) in solid.lumps.iter().enumerate() {
            cannot |= plane_meets(n, h, &lump.made, tiny, &mut |curve| {
                out.push(Cand {
                    curve,
                    of,
                    turn: false,
                })
            });
        }
    }
    for (a, one) in solid.lumps.iter().enumerate() {
        for other in &solid.lumps[a + 1..] {
            cannot |= if one.made.axis() == other.made.axis() {
                sides_meet(&one.made, &other.made, tiny, &mut |curve| {
                    out.push(Cand {
                        curve,
                        of: a,
                        turn: false,
                    })
                })
            } else {
                odd(&one.made, tiny)
                    .iter()
                    .any(|p| odd(&other.made, tiny).iter().any(|q| overlap(p, q, tiny)))
            };
        }
    }
    (out, cannot)
}

/// Where the plane across the axis `n` at `h` meets the skin of a body. True: in a curve that is no line and no circle.
fn plane_meets(n: usize, h: f64, made: &Made, tiny: f64, push: &mut impl FnMut(Curve)) -> bool {
    let axis = made.axis();
    let (from, to) = made.ends();
    let between = h > from + tiny && h < to - tiny;
    let (i, _) = across(axis);
    let (which, other) = if i == n { (0, 1) } else { (1, 0) };
    let beside = |d: f64, c: P2, sign: f64| {
        let mut p = [0.0; 2];
        p[which] = h;
        p[other] = c[other] + sign * d;
        p
    };
    match made {
        Made::Pushed { outline, .. } if axis == n => {
            if between {
                outline.edges.iter().for_each(|e| push(lifted(axis, e, h)));
            }
        }
        Made::Pushed { outline, .. } => {
            for edge in &outline.edges {
                match *edge {
                    Edge::Line { a, b } => {
                        let (da, db) = (a[which] - h, b[which] - h);
                        if (da > tiny && db < -tiny) || (da < -tiny && db > tiny) {
                            let t = da / (da - db);
                            push(upright(
                                axis,
                                [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])],
                                from,
                                to,
                            ));
                        }
                    }
                    Edge::Arc {
                        c,
                        r,
                        from: begin,
                        sweep,
                    } => {
                        let d = h - c[which];
                        if d.abs() < r {
                            for sign in [1.0, -1.0] {
                                let p = beside((r * r - d * d).sqrt(), c, sign);
                                if on_arc((p[1] - c[1]).atan2(p[0] - c[0]), begin, sweep, 1e-9) {
                                    push(upright(axis, p, from, to));
                                }
                            }
                        }
                    }
                }
            }
        }
        Made::Round { at, r, .. } if axis == n => {
            if between {
                push(Curve::Ring {
                    c: lift(axis, *at, h),
                    axis,
                    r: Made::radius(*r, from, to, h),
                    from: 0.0,
                    sweep: FULL,
                });
            }
        }
        Made::Round { at, r, .. } => {
            let d = (h - at[which]).abs();
            if (r[0] - r[1]).abs() > tiny {
                return d < r[0].max(r[1]) - tiny; // a cone, cut along its axis
            }
            if d < r[0] - tiny {
                for sign in [1.0, -1.0] {
                    push(upright(
                        axis,
                        beside((r[0] * r[0] - d * d).sqrt(), *at, sign),
                        from,
                        to,
                    ));
                }
            }
        }
    }
    false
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
fn sides_meet(one: &Made, other: &Made, tiny: f64, push: &mut impl FnMut(Curve)) -> bool {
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
fn odd(made: &Made, tiny: f64) -> Vec<(V3, V3)> {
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

fn overlap(p: &(V3, V3), q: &(V3, V3), tiny: f64) -> bool {
    (0..3).all(|k| p.0[k] < q.1[k] - tiny && q.0[k] < p.1[k] - tiny)
}

/// Where each round turns away from an eye that looks along an axis of the room: lines along the axis of the round.
pub fn turns(solid: &Solid, to_eye: V3) -> Vec<Cand> {
    let mut out = Vec::new();
    for (of, lump) in solid.lumps.iter().enumerate() {
        let axis = lump.made.axis();
        let (from, to) = lump.made.ends();
        let eye = flat(axis, to_eye);
        let l = eye[0].hypot(eye[1]);
        if l < 0.5 {
            continue; // the eye looks along the axis
        }
        let side = [-eye[1] / l, eye[0] / l];
        match &lump.made {
            Made::Round { at, r, .. } => {
                for s in [1.0, -1.0] {
                    let (a, b) = (
                        [at[0] + s * r[0] * side[0], at[1] + s * r[0] * side[1]],
                        [at[0] + s * r[1] * side[0], at[1] + s * r[1] * side[1]],
                    );
                    out.push(Cand {
                        curve: Curve::Line {
                            a: lift(axis, a, from),
                            b: lift(axis, b, to),
                        },
                        of,
                        turn: true,
                    });
                }
            }
            Made::Pushed { outline, .. } => {
                for edge in &outline.edges {
                    if let Edge::Arc {
                        c,
                        r,
                        from: begin,
                        sweep,
                    } = *edge
                    {
                        for s in [1.0, -1.0] {
                            if on_arc((s * side[1]).atan2(s * side[0]), begin, sweep, -1e-9) {
                                out.push(Cand {
                                    curve: upright(
                                        axis,
                                        [c[0] + s * r * side[0], c[1] + s * r * side[1]],
                                        from,
                                        to,
                                    ),
                                    of,
                                    turn: true,
                                });
                            }
                        }
                    }
                }
            }
        }
    }
    out
}
