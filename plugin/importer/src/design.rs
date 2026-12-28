//! The new design: the drawing's lines as one sketch of construction lines, and a picture of the page behind them, both on
//! the plane XY and at the size of the paper, in mm; and the part in its true size, when there is one.
//! Provenance: original code; the fields are those of SolidCraft's design format (docs/plugins.md, crates/doc, v0.75.0).

use pdf2sc_reader::Page;
use pdf2sc_reader::picture::Picture;
use serde_json::{Value, json};
use std::f64::consts::TAU;

const MM: f64 = 25.4 / 72.0;
/// The design format that SolidCraft's own tests at v0.75.0 write.
const FORMAT: &str = "solidcraft/98";

/// RFC 4648, with padding.
fn base64(bytes: &[u8]) -> String {
    const SIGNS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for three in bytes.chunks(3) {
        let n =
            three.iter().fold(0_u32, |n, b| (n << 8) | u32::from(*b)) << (8 * (3 - three.len()));
        for i in 0..4 {
            if i <= three.len() {
                out.push(char::from(SIGNS[(n >> (18 - 6 * i)) as usize & 63]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Construction lines: they are no profile, so nobody makes a solid of them by accident.
fn sketch(page: &Page, left: f64) -> Value {
    let mut points = vec![json!({"id": "origin", "pos": [0.0, 0.0], "fixed": true})];
    let mut curves = Vec::new();
    // The page has y down, the sketch y up.
    let mut point = |x: f64, y: f64| {
        let id = format!("p{}", points.len());
        points
            .push(json!({"id": id, "pos": [x * MM + left, (page.height - y) * MM], "fixed": true}));
        points.len() - 1
    };
    for (i, ([a, b], _)) in page.lines.iter().enumerate() {
        let id = format!("l{}", i + 1);
        let (a, b) = (point(a[0], a[1]), point(b[0], b[1]));
        curves.push(json!({"id": id, "type": "line", "a": a, "b": b, "construction": true}));
    }
    for (i, (arc, _)) in page.arcs.iter().enumerate() {
        let [x, y] = arc.centre;
        let c = point(x, y);
        if arc.sweep > TAU - 0.01 {
            let (id, r) = (format!("c{}", i + 1), arc.radius * MM);
            curves.push(json!({"id": id, "type": "circle", "c": c, "r": r, "construction": true}));
        } else {
            // With y up the arc runs the other way round.
            let id = format!("a{}", i + 1);
            let [a, b] = [arc.from + arc.sweep, arc.from]
                .map(|t| point(x + arc.radius * t.cos(), y + arc.radius * t.sin()));
            curves.push(
                json!({"id": id, "type": "arc", "c": c, "a": a, "b": b, "construction": true}),
            );
        }
    }
    json!({"points": points, "curves": curves, "constraints": []})
}

/// The ids of the sheet are 1 and 2.
pub const FIRST: u64 = 3;
/// mm between the sheet and the part.
const APART: f64 = 20.0;

/// What stands in the design besides the sheet.
#[derive(Default)]
pub struct More {
    pub params: Vec<Value>,
    pub features: Vec<Value>,
    pub body: Option<String>,
    /// Where the part begins from the left, in mm. The sheet lies left of it.
    pub from: Option<f64>,
}

/// Without a name of its own the design is called after the file.
pub fn design(page: &Page, picture: Option<&Picture>, more: &More) -> Value {
    let plane = json!({"type": "origin", "name": "XY"});
    let (width, height) = (page.width * MM, page.height * MM);
    let left = more.from.map_or(0.0, |x| x - APART - width);
    let canvases: Vec<Value> = picture
        .iter()
        .map(|p| {
            json!({
                "id": 2, "name": "Drawing", "format": "png", "data": base64(&p.png), "pixels": p.pixels, "plane": plane,
                "center": [left + width / 2.0, height / 2.0], "width": width, "opacity": 1.0, "locked": true,
            })
        })
        .collect();
    let mut features = vec![json!({
        "id": 1, "name": "Lines of the drawing", "type": "sketch", "plane": plane, "sketch": sketch(page, left),
    })];
    features.extend(more.features.iter().cloned());
    let mut out = json!({
        "format": FORMAT, "name": "", "units": "mm", "params": more.params,
        "next_id": FIRST + more.features.len() as u64, "features": features, "canvases": canvases,
    });
    if let Some(body) = &more.body {
        out["reserved_body_names"] = json!([body]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::base64;

    #[test]
    fn base64_is_that_of_rfc_4648() {
        for (plain, coded) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64(plain.as_bytes()), coded);
        }
    }
}
