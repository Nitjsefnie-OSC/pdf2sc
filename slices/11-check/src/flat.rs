//! Lines and arcs on a plane: a view of the part as it is drawn again, and the strokes of the sheet. Pieces on one straight
//! line or on one circle are joined, and a seen piece takes the place of a hidden one under it, as on a drawing.
//! Provenance: original code; school geometry.

use crate::geo::{FULL, P2, far, on_arc, turn};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Path {
    Line {
        a: P2,
        b: P2,
    },
    /// Around `c` from the angle `from`, `sweep` far.
    Arc {
        c: P2,
        r: f64,
        from: f64,
        sweep: f64,
    },
}

impl Path {
    pub fn long(&self) -> f64 {
        match *self {
            Path::Line { a, b } => far(a, b),
            Path::Arc { r, sweep, .. } => r * sweep.abs(),
        }
    }

    /// The point at the share `s` of its length.
    pub fn at(&self, s: f64) -> P2 {
        match *self {
            Path::Line { a, b } => [a[0] + s * (b[0] - a[0]), a[1] + s * (b[1] - a[1])],
            Path::Arc { c, r, from, sweep } => [
                c[0] + r * (from + s * sweep).cos(),
                c[1] + r * (from + s * sweep).sin(),
            ],
        }
    }

    /// How far a point is from it.
    pub fn off(&self, p: P2) -> f64 {
        match *self {
            Path::Line { a, b } => {
                let (e, l) = ([b[0] - a[0], b[1] - a[1]], far(a, b));
                if l < 1e-12 {
                    return far(p, a);
                }
                let s = (((p[0] - a[0]) * e[0] + (p[1] - a[1]) * e[1]) / (l * l)).clamp(0.0, 1.0);
                far(p, [a[0] + s * e[0], a[1] + s * e[1]])
            }
            Path::Arc { c, r, from, sweep } => {
                if on_arc((p[1] - c[1]).atan2(p[0] - c[0]), from, sweep, 0.0) {
                    (far(p, c) - r).abs()
                } else {
                    far(p, self.at(0.0)).min(far(p, self.at(1.0)))
                }
            }
        }
    }

    pub fn is_round(&self) -> bool {
        matches!(self, Path::Arc { .. })
    }

    /// The same path, `k` times as large, turned over (y down) and moved: from a view of the part onto the page.
    pub fn on_page(&self, k: f64, at: P2) -> Path {
        let put = |p: P2| [at[0] + k * p[0], at[1] - k * p[1]];
        match *self {
            Path::Line { a, b } => Path::Line {
                a: put(a),
                b: put(b),
            },
            Path::Arc { c, r, from, sweep } => Path::Arc {
                c: put(c),
                r: r * k,
                from: -from,
                sweep: -sweep,
            },
        }
    }
}

/// A piece of a view: `seen` or hidden; `of`: the body of the part that it comes from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub path: Path,
    pub seen: bool,
    pub of: usize,
}

/// (from, to, the body) along one line or around one circle.
type Run = (f64, f64, usize);

fn joined(mut runs: Vec<Run>, slack: f64) -> Vec<Run> {
    runs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<Run> = Vec::new();
    for run in runs {
        match out.last_mut() {
            Some(last) if run.0 <= last.1 + slack => last.1 = last.1.max(run.1),
            _ => out.push(run),
        }
    }
    out
}

fn without(runs: Vec<Run>, taken: &[Run], slack: f64) -> Vec<Run> {
    let mut out = Vec::new();
    for (mut a, b, of) in runs {
        for t in taken {
            if t.1 <= a + slack || t.0 >= b - slack {
                continue;
            }
            if t.0 > a + slack {
                out.push((a, t.0, of));
            }
            a = a.max(t.1);
        }
        if b > a + slack {
            out.push((a, b, of));
        }
    }
    out
}

/// Joins what lies on one line or one circle. A seen piece hides a hidden one under it. `small`: what counts as the same place.
pub fn tidy(pieces: &[Piece], small: f64) -> Vec<Piece> {
    // A straight line by its way (an angle below half a turn) and how far it passes from the corner 0, 0.
    let mut lines: Vec<(f64, f64, [Vec<Run>; 2])> = Vec::new();
    let mut rings: Vec<(P2, f64, [Vec<Run>; 2])> = Vec::new();
    for piece in pieces {
        let kind = usize::from(piece.seen);
        match piece.path {
            Path::Line { a, b } => {
                let l = far(a, b);
                if l < small {
                    continue;
                }
                // Each line has one way: to the right, or up where it stands.
                let d = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
                let back = d[0] < -1e-9 || (d[0].abs() <= 1e-9 && d[1] < 0.0);
                let (a, b, d) = if back {
                    (b, a, [-d[0], -d[1]])
                } else {
                    (a, b, d)
                };
                let (angle, beside) = (d[1].atan2(d[0]), a[1] * d[0] - a[0] * d[1]);
                let run = (
                    a[0] * d[0] + a[1] * d[1],
                    b[0] * d[0] + b[1] * d[1],
                    piece.of,
                );
                let same = |x: &(f64, f64, [Vec<Run>; 2])| {
                    (x.0 - angle).abs() < 1e-7 && (x.1 - beside).abs() < small
                };
                match lines.iter_mut().find(|x| same(x)) {
                    Some(found) => found.2[kind].push(run),
                    None => {
                        let mut runs = [Vec::new(), Vec::new()];
                        runs[kind].push(run);
                        lines.push((angle, beside, runs));
                    }
                }
            }
            Path::Arc { c, r, from, sweep } => {
                let (begin, gone) = if sweep < 0.0 {
                    (turn(from + sweep), -sweep)
                } else {
                    (turn(from), sweep)
                };
                let mut runs = vec![(begin, (begin + gone).min(FULL), piece.of)];
                if begin + gone > FULL {
                    runs.push((0.0, begin + gone - FULL, piece.of));
                }
                match rings
                    .iter_mut()
                    .find(|x| far(x.0, c) < small && (x.1 - r).abs() < small)
                {
                    Some(found) => found.2[kind].extend(runs),
                    None => {
                        let mut both = [Vec::new(), Vec::new()];
                        both[kind] = runs;
                        rings.push((c, r, both));
                    }
                }
            }
        }
    }
    let mut out = Vec::new();
    for (angle, beside, [hidden, seen]) in lines {
        let d = [angle.cos(), angle.sin()];
        let seen = joined(seen, small);
        let hidden = without(joined(hidden, small), &seen, small);
        for (runs, is_seen) in [(seen, true), (hidden, false)] {
            for (a, b, of) in runs {
                let put = |s: f64| [s * d[0] - beside * d[1], s * d[1] + beside * d[0]];
                out.push(Piece {
                    path: Path::Line {
                        a: put(a),
                        b: put(b),
                    },
                    seen: is_seen,
                    of,
                });
            }
        }
    }
    for (c, r, [hidden, seen]) in rings {
        let slack = small / r.max(small);
        let seen = joined(seen, slack);
        let hidden = without(joined(hidden, slack), &seen, slack);
        for (mut runs, is_seen) in [(seen, true), (hidden, false)] {
            // A piece that ends at the full turn and one that begins at 0 are one.
            if runs.len() > 1 && runs[0].0 <= slack && runs[runs.len() - 1].1 >= FULL - slack {
                let first = runs.remove(0);
                if let Some(last) = runs.last_mut() {
                    last.1 += first.1;
                }
            }
            for (a, b, of) in runs {
                let sweep = if b - a >= FULL - 2.0 * slack {
                    FULL
                } else {
                    b - a
                };
                out.push(Piece {
                    path: Path::Arc {
                        c,
                        r,
                        from: if sweep == FULL { 0.0 } else { a },
                        sweep,
                    },
                    seen: is_seen,
                    of,
                });
            }
        }
    }
    out
}

/// Points along a path, `step` apart and at least three, none nearer to an end than `clear`.
pub fn dots(path: &Path, step: f64, clear: f64) -> Vec<P2> {
    let l = path.long();
    if l <= 2.0 * clear || l <= 0.0 {
        return Vec::new();
    }
    let n = (((l - 2.0 * clear) / step).ceil() as usize).max(2);
    (0..=n)
        .map(|i| path.at((clear + (l - 2.0 * clear) * i as f64 / n as f64) / l))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pieces_on_one_line_are_one_and_seen_hides_hidden() {
        let line = |a: f64, b: f64, seen| Piece {
            path: Path::Line {
                a: [a, 2.0],
                b: [b, 2.0],
            },
            seen,
            of: 0,
        };
        let out = tidy(
            &[
                line(0.0, 4.0, true),
                line(4.0, 6.0, true),
                line(10.0, 5.0, false),
                line(0.0, 1.0, false),
            ],
            1e-6,
        );
        assert_eq!(out.len(), 2, "{out:?}");
        assert!(
            out.iter()
                .any(|p| p.seen && (p.path.long() - 6.0).abs() < 1e-9)
        );
        assert!(
            out.iter()
                .any(|p| !p.seen && (p.path.long() - 4.0).abs() < 1e-9)
        );
    }

    #[test]
    fn four_quarters_are_one_circle() {
        let q = |i: f64| Piece {
            path: Path::Arc {
                c: [1.0, 1.0],
                r: 2.0,
                from: i * FULL / 4.0,
                sweep: FULL / 4.0,
            },
            seen: true,
            of: 0,
        };
        let out = tidy(&[q(0.0), q(2.0), q(1.0), q(3.0)], 1e-6);
        assert_eq!(out.len(), 1);
        assert!((out[0].path.long() - 2.0 * FULL).abs() < 1e-9);
    }

    #[test]
    fn a_point_is_as_far_from_an_arc_as_from_its_nearest_end_when_it_is_beside_it() {
        let arc = Path::Arc {
            c: [0.0, 0.0],
            r: 1.0,
            from: 0.0,
            sweep: FULL / 4.0,
        };
        assert!((arc.off([2.0, 2.0]) - (8.0f64.sqrt() - 1.0)).abs() < 1e-12);
        assert!((arc.off([-1.0, 0.0]) - 2.0f64.sqrt()).abs() < 1e-12);
    }
}
