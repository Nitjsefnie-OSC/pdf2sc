//! The faces of a part without their ends, and where a line or a circle runs through one.
//! Provenance: original code; the geometry of planes, cylinders and cones, as in any schoolbook.

use crate::meet::meet;
use crate::path::{Path, SAME, at_axis, dot, go, roots, turns, unit};
use crate::solid::{P3, Shape, Side, Solid, others};
use std::f64::consts::{PI, TAU};

#[derive(Clone, Copy, Debug)]
pub enum Surface {
    /// All places p with `normal` · p = `at`.
    Plane { normal: P3, at: f64 },
    /// Around a line along `axis`, which stands at `centre` in the two other axes.
    Round {
        axis: usize,
        centre: [f64; 2],
        radius: f64,
    },
    /// Around the axis X: at x its radius is `start` + `grow` * x.
    Cone { start: f64, grow: f64 },
}

impl Surface {
    /// How far a place is from it, about.
    pub fn off(&self, p: P3) -> f64 {
        match *self {
            Surface::Plane { normal, at } => (dot(normal, p) - at).abs(),
            Surface::Round {
                axis,
                centre,
                radius,
            } => {
                let [a, b] = others(axis);
                ((p[a] - centre[0]).hypot(p[b] - centre[1]) - radius).abs()
            }
            Surface::Cone { start, grow } => (p[1].hypot(p[2]) - start - grow * p[0]).abs(),
        }
    }

    /// The way straight out of it at a place on it.
    pub fn normal(&self, p: P3) -> P3 {
        let one = |v: P3| {
            let long = dot(v, v).sqrt().max(1e-12);
            v.map(|n| n / long)
        };
        match *self {
            Surface::Plane { normal, .. } => normal,
            Surface::Round { axis, centre, .. } => {
                let [a, b] = others(axis);
                one(at_axis([p[a] - centre[0], p[b] - centre[1]], axis, 0.0))
            }
            Surface::Cone { grow, .. } => one([-grow * p[1].hypot(p[2]), p[1], p[2]]),
        }
    }

    /// Where a path runs through it. A path that lies in it gives nothing, or places that are no harm.
    pub fn on(&self, path: &Path) -> Vec<f64> {
        match (*self, *path) {
            (Surface::Plane { normal, at }, Path::Line { from, way }) => {
                let by = dot(normal, way);
                if by.abs() < 1e-12 {
                    return Vec::new();
                }
                vec![(at - dot(normal, from)) / by]
            }
            (
                Surface::Round {
                    axis,
                    centre,
                    radius,
                },
                Path::Line { from, way },
            ) => {
                let [a, b] = others(axis);
                let (u, v) = (from[a] - centre[0], from[b] - centre[1]);
                roots(
                    way[a] * way[a] + way[b] * way[b],
                    u * way[a] + v * way[b],
                    u * u + v * v - radius * radius,
                )
            }
            (Surface::Cone { start, grow }, Path::Line { from, way }) => {
                let r = start + grow * from[0];
                roots(
                    way[1] * way[1] + way[2] * way[2] - grow * grow * way[0] * way[0],
                    from[1] * way[1] + from[2] * way[2] - r * grow * way[0],
                    from[1] * from[1] + from[2] * from[2] - r * r,
                )
            }
            (
                Surface::Plane { normal, at },
                Path::Circle {
                    axis,
                    centre,
                    radius,
                },
            ) => {
                let [a, b] = others(axis);
                let rest = at - dot(normal, centre);
                turns(radius * normal[a], radius * normal[b], rest)
            }
            (
                Surface::Round {
                    axis: its,
                    centre: middle,
                    radius: r,
                },
                Path::Circle {
                    axis,
                    centre,
                    radius,
                },
            ) => {
                let [a, b] = others(axis);
                if its == axis {
                    let (u, v) = (centre[a] - middle[0], centre[b] - middle[1]);
                    let w = (r * r - radius * radius - u * u - v * v) / 2.0;
                    return turns(radius * u, radius * v, w);
                }
                // Seen along its own axis the circle is a straight line: at `axis` it stays where it is.
                let two = others(its);
                let mine = usize::from(two[1] != axis);
                let off = centre[axis] - middle[1 - mine];
                let half = r * r - off * off;
                if half < 0.0 {
                    return Vec::new();
                }
                let along = two[mine];
                let way = if along == a { [1.0, 0.0] } else { [0.0, 1.0] };
                let to = |s: f64| middle[mine] + s * half.sqrt() - centre[along];
                [-1.0, 1.0]
                    .into_iter()
                    .flat_map(|s| turns(radius * way[0], radius * way[1], to(s)))
                    .collect()
            }
            // Both are around the axis X.
            (Surface::Cone { .. }, Path::Circle { .. }) => Vec::new(),
        }
    }

    fn same(&self, other: &Surface) -> bool {
        match (*self, *other) {
            (Surface::Plane { normal: a, at: p }, Surface::Plane { normal: b, at: q }) => {
                let way = dot(a, b);
                way.abs() > 1.0 - 1e-12 && (p - q * way.signum()).abs() < SAME
            }
            (
                Surface::Round {
                    axis: a,
                    centre: p,
                    radius: r,
                },
                Surface::Round {
                    axis: b,
                    centre: q,
                    radius: s,
                },
            ) => a == b && (r - s).abs() < SAME && (p[0] - q[0]).hypot(p[1] - q[1]) < SAME,
            (Surface::Cone { start: a, grow: b }, Surface::Cone { start: c, grow: d }) => {
                (a - c).abs() < SAME && (b - d).abs() < 1e-9
            }
            _ => false,
        }
    }
}

/// All faces of a part, each once.
pub fn surfaces(solid: &Solid) -> Vec<Surface> {
    let mut out: Vec<Surface> = Vec::new();
    let mut add = |s: Surface| {
        if !out.iter().any(|o| o.same(&s)) {
            out.push(s);
        }
    };
    let flat = |axis: usize, at: f64| Surface::Plane {
        normal: unit(axis),
        at,
    };
    for (shape, _) in &solid.shapes {
        match shape {
            Shape::Half { axis, at, .. } => add(flat(*axis, *at)),
            Shape::Long { axis, sides, reach } => {
                let near = |at: &&f64| at.abs() < 1e8;
                reach
                    .iter()
                    .filter(near)
                    .for_each(|at| add(flat(*axis, *at)));
                for side in sides {
                    match *side {
                        Side::Line(p, q) => {
                            let (u, v) = (q[0] - p[0], q[1] - p[1]);
                            let long = u.hypot(v);
                            if long > SAME {
                                let normal = at_axis([v / long, -u / long], *axis, 0.0);
                                let at = dot(normal, at_axis(p, *axis, 0.0));
                                add(Surface::Plane { normal, at });
                            }
                        }
                        Side::Arc { centre, radius, .. } => add(Surface::Round {
                            axis: *axis,
                            centre,
                            radius,
                        }),
                    }
                }
            }
            Shape::Around(sides) => {
                for side in sides {
                    let Side::Line(p, q) = *side else { continue };
                    if p[1].max(q[1]) < SAME {
                        continue; // the axis itself
                    }
                    if (p[0] - q[0]).abs() < SAME {
                        add(flat(0, p[0]));
                    } else if (p[1] - q[1]).abs() < SAME {
                        add(Surface::Round {
                            axis: 0,
                            centre: [0.0, 0.0],
                            radius: p[1],
                        });
                    } else {
                        let grow = (q[1] - p[1]) / (q[0] - p[0]);
                        add(Surface::Cone {
                            start: p[1] - grow * p[0],
                            grow,
                        });
                    }
                }
            }
        }
    }
    out
}

/// The lines on a surface along which it turns away from an eye that looks along `way`.
pub fn outline(surface: &Surface, way: usize) -> Vec<Path> {
    match *surface {
        Surface::Round {
            axis,
            centre,
            radius,
        } if axis != way => {
            let side = 3 - axis - way;
            let middle = at_axis(centre, axis, 0.0);
            let line = |s: f64| Path::Line {
                from: go(middle, unit(side), s * radius),
                way: unit(axis),
            };
            vec![line(-1.0), line(1.0)]
        }
        Surface::Cone { .. } if way != 0 => {
            let through = Surface::Plane {
                normal: unit(way),
                at: 0.0,
            };
            meet(&through, surface).unwrap_or_default()
        }
        _ => Vec::new(),
    }
}

/// Lines on a round surface, from one end to the other, close enough to each other to find where another one runs across it.
pub fn rulings(surface: &Surface) -> Vec<Path> {
    const N: usize = 90;
    let turn = |i: usize| (i as f64 + 0.37) * TAU / N as f64;
    match *surface {
        Surface::Round {
            axis,
            centre,
            radius,
        } => (0..N)
            .map(|i| {
                let (sin, cos) = turn(i).sin_cos();
                let at = [centre[0] + radius * cos, centre[1] + radius * sin];
                Path::Line {
                    from: at_axis(at, axis, 0.0),
                    way: unit(axis),
                }
            })
            .collect(),
        Surface::Cone { .. } => (0..N)
            .flat_map(|i| {
                let (sin, cos) = (turn(i) * PI / TAU).sin_cos();
                let through = Surface::Plane {
                    normal: [0.0, cos, sin],
                    at: 0.0,
                };
                meet(&through, surface).unwrap_or_default()
            })
            .collect(),
        Surface::Plane { .. } => Vec::new(),
    }
}
