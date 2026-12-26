//! Whether a size fits its marks on the drawing. The file does not say it, because it follows from the
//! places and the scale (docs/decisions/3-dimension-file.md), so it is measured here again.
//! Provenance: original code after web/page/judge.js and web/page/geometry.js of this repository, with
//! the same margins (docs/decisions/2-web-page.md); school geometry.

use crate::file::{Dimension, Drawing, Kind};

/// Of the value: what a print or a scan is stretched.
const SHARE: f64 = 0.02;
/// Of the page's longer side: how well a hand sets a point.
const HAND: f64 = 0.002;

type Point = [f64; 2];

fn distance(p: Point, q: Point) -> f64 {
    (q[0] - p[0]).hypot(q[1] - p[1])
}

/// The radius of the circle through three points; none when they are nearly on a line.
fn radius(a: Point, b: Point, c: Point) -> Option<f64> {
    let (bx, by, cx, cy) = (b[0] - a[0], b[1] - a[1], c[0] - a[0], c[1] - a[1]);
    let cross = 2.0 * (bx * cy - by * cx);
    let longest = distance(a, b).max(distance(b, c)).max(distance(a, c));
    if cross.abs() < 0.01 * longest * longest {
        return None;
    }
    let (bb, cc) = (bx * bx + by * by, cx * cx + cy * cy);
    Some(((cy * bb - by * cc) / cross).hypot((bx * cc - cx * bb) / cross))
}

fn angle(corner: Point, p: Point, q: Point) -> f64 {
    let (ax, ay) = (p[0] - corner[0], p[1] - corner[1]);
    let (bx, by) = (q[0] - corner[0], q[1] - corner[1]);
    (ax * by - ay * bx)
        .atan2(ax * bx + ay * by)
        .abs()
        .to_degrees()
}

/// What the marks measure, in the unit of the size, when that does not fit its value. None when it fits,
/// or when nothing can be compared.
pub fn misfit(d: &Dimension, drawing: &Drawing) -> Option<f64> {
    let value = d.value?;
    let hand = HAND * drawing.page.width.max(drawing.page.height);
    let scale = drawing.scale.as_ref();
    let factor = scale.map(|s| s.distance / distance(s.from, s.to));
    let (measured, margin) = match (d.kind, d.points.as_slice()) {
        (Kind::Length, &[p, q]) => (distance(p, q) * factor?, hand * factor?),
        (Kind::Radius, &[a, b, c]) => (radius(a, b, c)? * factor?, hand * factor?),
        (Kind::Diameter, &[a, b, c]) => (2.0 * radius(a, b, c)? * factor?, 2.0 * hand * factor?),
        (Kind::Angle, &[corner, p, q]) => {
            let side = distance(corner, p).min(distance(corner, q));
            (angle(corner, p, q), hand.atan2(side).to_degrees().max(1.0))
        }
        _ => return None,
    };
    let (off, margin) = if d.kind == Kind::Angle {
        // An angle can also be meant the long way round.
        let round = (360.0 - measured - value).abs();
        ((measured - value).abs().min(round), margin)
    } else {
        ((measured - value).abs(), margin.max(SHARE * value))
    };
    (off > margin).then_some(measured)
}

/// A number for a person: at most `places` decimals, and no zeros at its end.
pub fn tidy(n: f64, places: usize) -> String {
    let text = format!("{n:.places$}");
    if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.').into()
    } else {
        text
    }
}
