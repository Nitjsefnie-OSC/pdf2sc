//! Marks as CAD programs draw them, with a few strokes: diameter, degree, inch, plus and minus.
//! Provenance: original code.

use crate::paint::{Lot, Shape};
use std::f32::consts::TAU;

/// A straight stroke, `thick` wide.
pub fn stroke(a: [f32; 2], b: [f32; 2], thick: f32) -> Shape {
    let d = [b[0] - a[0], b[1] - a[1]];
    let long = d[0].hypot(d[1]).max(1e-6);
    let n = [-d[1] / long * thick / 2.0, d[0] / long * thick / 2.0];
    let c = [
        [a[0] + n[0], a[1] + n[1]],
        [b[0] + n[0], b[1] + n[1]],
        [b[0] - n[0], b[1] - n[1]],
        [a[0] - n[0], a[1] - n[1]],
    ];
    (0..4).map(|k| [c[k], c[(k + 1) % 4]]).collect()
}

/// Part of a ring as strokes.
pub fn ring(m: [f32; 2], [rx, ry]: [f32; 2], from: f32, sweep: f32, thick: f32) -> Shape {
    let at = |k: usize| {
        let (s, c) = (from + sweep * k as f32 / 24.0).sin_cos();
        [m[0] + rx * c, m[1] + ry * s]
    };
    (0..24)
        .flat_map(|k| stroke(at(k), at(k + 1), thick))
        .collect()
}

/// The sign of a diameter as CAD programs draw it: a ring and a slanted stroke that goes over it.
fn diameter(lot: &mut Lot) -> Shape {
    let (r, thick) = (lot.between(0.33, 0.5), lot.between(0.05, 0.14));
    let (more, turn) = (lot.between(1.0, 1.5), lot.between(0.75, 1.25));
    let (s, c) = turn.sin_cos();
    let m = [r, -lot.between(0.42, 0.55)];
    let wide = r * lot.between(0.8, 1.0);
    let mut out = ring(m, [wide, r], 0.0, TAU, thick);
    let end = |k: f32| [m[0] + k * r * more * c, m[1] - k * r * more * s];
    out.extend(stroke(end(-1.0), end(1.0), thick));
    out
}

fn degree(lot: &mut Lot) -> Shape {
    let r = lot.between(0.1, 0.2);
    let m = [r, -1.0 + r + lot.between(-0.1, 0.08)];
    ring(m, [r, r], 0.0, TAU, lot.between(0.05, 0.12))
}

/// Marks that a program draws with a few strokes, as thin as a line of the drawing.
pub fn mark(c: char, lot: &mut Lot) -> Option<Shape> {
    let thick = lot.between(0.04, 0.14);
    Some(match c {
        'Ø' => diameter(lot),
        '°' => degree(lot),
        '\'' | '"' => {
            let high = lot.between(0.22, 0.45);
            let mut out = stroke([0.0, -1.0], [0.0, -1.0 + high], thick);
            if c == '"' {
                let x = lot.between(0.15, 0.32);
                out.extend(stroke([x, -1.0], [x, -1.0 + high], thick));
            }
            out
        }
        '-' | '=' => {
            let (wide, y) = (lot.between(0.3, 0.75), -lot.between(0.35, 0.5));
            let mut out = stroke([0.0, y], [wide, y], thick);
            if c == '=' {
                let y = y + lot.between(0.2, 0.3);
                out.extend(stroke([0.0, y], [wide, y], thick));
            }
            out
        }
        '+' | '±' => {
            let (r, y) = (lot.between(0.22, 0.4), -lot.between(0.45, 0.6));
            let mut out = stroke([-r, y], [r, y], thick);
            out.extend(stroke([0.0, y - r], [0.0, y + r], thick));
            if c == '±' {
                let y = (y + r + lot.between(0.03, 0.18)).min(0.0);
                out.extend(stroke([-r, y], [r, y], thick));
            }
            out
        }
        '2' => {
            // The 2 of some programs is an S from the other side: level in the middle.
            let (r, wide) = (lot.between(0.2, 0.28), lot.between(0.55, 0.75));
            let (x, half) = (wide - r, TAU / 4.0);
            let mut out = ring([r, -1.0 + r], [r, r], TAU / 2.0, half, thick);
            out.extend(stroke([r, -1.0], [x, -1.0], thick));
            out.extend(ring([x, -1.0 + r], [r, r], -half, 2.0 * half, thick));
            let y = -1.0 + 2.0 * r;
            out.extend(stroke([x, y], [r, y], thick));
            let low = -y / 2.0;
            let low = low.min(r);
            out.extend(ring([low, y + low], [low, low], TAU / 2.0, half, thick));
            out.extend(stroke([0.0, y + low], [0.0, 0.0], thick));
            out.extend(stroke([0.0, 0.0], [wide, 0.0], thick));
            out
        }
        '|' | '1' | '/' => {
            let lean = lot.between(0.25, 0.7);
            let over = lot.between(-0.05, 0.2);
            match c {
                '/' => stroke([0.0, over], [lean, -1.0 - over], thick),
                '|' => stroke([0.0, 0.0], [0.0, -1.0], thick),
                _ => {
                    let back = [-lot.between(0.15, 0.35), -lot.between(0.72, 0.9)];
                    let mut out = stroke([0.0, 0.0], [0.0, -1.0], thick);
                    out.extend(stroke([0.0, -1.0], back, thick));
                    out
                }
            }
        }
        _ => return None,
    })
}
