//! The lines and circles in which two faces meet.
//! Provenance: original code; the geometry of planes, cylinders and cones, as in any schoolbook.

use crate::path::{Path, SAME, at_axis, cross, dot, go, unit};
use crate::solid::others;
use crate::surfaces::Surface;

/// The lines and circles that two surfaces have in common; `None` when it is a line of another kind.
pub fn meet(one: &Surface, other: &Surface) -> Option<Vec<Path>> {
    Some(match (*one, *other) {
        (Surface::Plane { normal: a, at: p }, Surface::Plane { normal: b, at: q }) => {
            let way = cross(a, b);
            let square = dot(way, way);
            if square < 1e-12 {
                return Some(Vec::new());
            }
            let from = go([0.0; 3], cross(b, way), p / square);
            let from = go(from, cross(way, a), q / square);
            let way = way.map(|n| n / square.sqrt());
            vec![Path::Line { from, way }]
        }
        (
            Surface::Plane { normal, at },
            Surface::Round {
                axis,
                centre,
                radius,
            },
        ) => {
            let [a, b] = others(axis);
            if normal[a].hypot(normal[b]) < 1e-9 {
                let centre = at_axis(centre, axis, at / normal[axis]);
                return Some(vec![Path::Circle {
                    axis,
                    centre,
                    radius,
                }]);
            }
            if normal[axis].abs() > 1e-9 {
                return None;
            }
            let off = at - normal[a] * centre[0] - normal[b] * centre[1];
            // A plane that only touches it is one along which it goes on without an edge.
            let half = if (off.abs() - radius).abs() < SAME {
                0.0
            } else if off.abs() > radius {
                return Some(Vec::new());
            } else {
                (radius * radius - off * off).sqrt()
            };
            let line = |s: f64| {
                let u = centre[0] + off * normal[a] - s * half * normal[b];
                let v = centre[1] + off * normal[b] + s * half * normal[a];
                Path::Line {
                    from: at_axis([u, v], axis, 0.0),
                    way: unit(axis),
                }
            };
            if half == 0.0 {
                vec![line(0.0)]
            } else {
                vec![line(-1.0), line(1.0)]
            }
        }
        (Surface::Plane { normal, at }, Surface::Cone { start, grow }) => {
            if normal[1].hypot(normal[2]) < 1e-9 {
                let x = at / normal[0];
                return Some(around(x, start + grow * x));
            }
            if normal[0].abs() > 1e-9 || at.abs() > SAME {
                return None;
            }
            let side = |s: f64| {
                let long = (1.0 + grow * grow).sqrt();
                let out = [0.0, -s * normal[2], s * normal[1]];
                let way = go(unit(0), out, grow).map(|n| n / long);
                Path::Line {
                    from: go([0.0; 3], out, start),
                    way,
                }
            };
            vec![side(-1.0), side(1.0)]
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
        ) => {
            if a != b {
                return None;
            }
            let (u, v) = (q[0] - p[0], q[1] - p[1]);
            let far = u.hypot(v);
            if far < SAME || far > r + s + SAME || far < (r - s).abs() - SAME {
                return Some(Vec::new());
            }
            let along = (far * far + r * r - s * s) / (2.0 * far);
            let half = (r * r - along * along).max(0.0).sqrt();
            let line = |side: f64| {
                let x = p[0] + (along * u - side * half * v) / far;
                let y = p[1] + (along * v + side * half * u) / far;
                Path::Line {
                    from: at_axis([x, y], a, 0.0),
                    way: unit(a),
                }
            };
            vec![line(-1.0), line(1.0)]
        }
        (
            Surface::Round {
                axis,
                centre,
                radius,
            },
            Surface::Cone { start, grow },
        ) => {
            if axis != 0 || centre[0].hypot(centre[1]) > SAME {
                return None;
            }
            around((radius - start) / grow, radius)
        }
        (Surface::Cone { start: a, grow: b }, Surface::Cone { start: c, grow: d }) => {
            if (b - d).abs() < 1e-9 {
                return Some(Vec::new());
            }
            let x = (c - a) / (b - d);
            around(x, a + b * x)
        }
        _ => return meet(other, one),
    })
}

/// A circle around the axis X.
fn around(x: f64, radius: f64) -> Vec<Path> {
    let circle = Path::Circle {
        axis: 0,
        centre: [x, 0.0, 0.0],
        radius,
    };
    Vec::from_iter((radius > SAME).then_some(circle))
}
