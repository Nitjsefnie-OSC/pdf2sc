//! Points, boxes and ways on a page, y down.
//! Provenance: school geometry; port of `web/page/geometry.js` and of the small helpers of `web/page/read-lines.js`.

use crate::shapes::{Point, distance};

/// A box: its least x and y, then its largest.
pub type Area = [f64; 4];

pub fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

pub fn cross(a: Point, b: Point) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

pub fn minus(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}

/// The point `s` further along `way`.
pub fn along(p: Point, way: Point, s: f64) -> Point {
    [p[0] + way[0] * s, p[1] + way[1] * s]
}

pub fn unit(a: Point) -> Point {
    let long = a[0].hypot(a[1]);
    if long == 0.0 {
        return a;
    }
    [a[0] / long, a[1] / long]
}

pub fn back(a: Point) -> Point {
    [-a[0], -a[1]]
}

pub fn middle(a: Point, b: Point) -> Point {
    [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
}

pub fn around(p: Point, r: f64) -> Area {
    [p[0] - r, p[1] - r, p[0] + r, p[1] + r]
}

pub fn box_of(points: &[Point]) -> Area {
    points.iter().fold(
        [
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        ],
        |b, p| {
            [
                b[0].min(p[0]),
                b[1].min(p[1]),
                b[2].max(p[0]),
                b[3].max(p[1]),
            ]
        },
    )
}

pub fn grown(b: Area, by: f64) -> Area {
    [b[0] - by, b[1] - by, b[2] + by, b[3] + by]
}

/// Does the point lie in the box, or up to `more` outside of it?
pub fn holds(b: Area, p: Point, more: f64) -> bool {
    p[0] > b[0] - more && p[0] < b[2] + more && p[1] > b[1] - more && p[1] < b[3] + more
}

/// How far the point is from the piece of line a-b.
pub fn to_segment(p: Point, a: Point, b: Point) -> f64 {
    let way = minus(b, a);
    let long = dot(way, way);
    let t = if long == 0.0 {
        0.0
    } else {
        (dot(minus(p, a), way) / long).clamp(0.0, 1.0)
    };
    distance(p, along(a, way, t))
}

/// To a hundredth of a point, as the page writes its places.
pub fn round(p: Point) -> Point {
    p.map(|v| (v * 100.0).round() / 100.0)
}
