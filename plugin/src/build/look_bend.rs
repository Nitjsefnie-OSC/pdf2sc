//! The edge where two faces of the built part meet with only a slight bend. SolidCraft's picture leaves it out: it is neither among
//! the edges with a bend nor among those without one. A sheet may show it (#201). It is there when one view shows the bend, and
//! another one has a corner at both ends of the edge.
//! Provenance: original code; plane geometry. That the edge is left out was seen in SolidCraft's own answer for a built part.

use super::look::{Built, NEAR};
use super::page::{Line, P, dist, near};
use super::sides::{page_at, place_on, runs, toward};

/// Degrees: less is no bend, and an edge with more of it is in the picture.
const BENT: std::ops::Range<f64> = 0.3..10.0;

/// The ends of the lines and rounds that are seen, each with the way that leads from there along it.
fn ends(part: &Built) -> Vec<(P, P)> {
    let mut out = Vec::new();
    for (a, b) in &part.seen.lines {
        let long = dist(*a, *b);
        let way = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
        out.extend([(*a, way), (*b, [-way[0], -way[1]])]);
    }
    for c in part.seen.arcs.iter().filter(|c| !c.whole()) {
        let (from, to) = (c.from, c.from + c.sweep);
        let [a, b] = c.ends();
        out.extend([(a, [-from.sin(), from.cos()]), (b, [to.sin(), -to.cos()])]);
    }
    out
}

/// Where the outline of a view bends slightly.
fn bends(part: &Built) -> Vec<P> {
    let all = ends(part);
    let mut out: Vec<P> = Vec::new();
    for (i, (p, a)) in all.iter().enumerate() {
        let bent = all[..i].iter().any(|(q, b)| {
            let (on, off) = (-(a[0] * b[0] + a[1] * b[1]), a[0] * b[1] - a[1] * b[0]);
            dist(*p, *q) < 0.05 && BENT.contains(&off.abs().atan2(on).to_degrees())
        });
        if bent && !out.iter().any(|q| dist(*p, *q) < 0.05) {
            out.push(*p);
        }
    }
    out
}

/// For each view the edges at such bends that the other views show.
pub fn slight(built: &[Built]) -> Vec<Vec<Line>> {
    let mut out = vec![Vec::new(); built.len()];
    for (i, part) in built.iter().enumerate() {
        let (away, ways) = (toward(part.view.role).0, runs(part.view.role));
        for p in bends(part) {
            for (j, other) in built.iter().enumerate().filter(|(j, _)| *j != i) {
                let there = runs(other.view.role);
                // The edge runs along the way that the first view looks.
                let Some(m) = (0..2).find(|m| there[1 - m].0 == away) else {
                    continue;
                };
                let Some(k) = (0..2).find(|k| ways[*k].0 == there[m].0) else {
                    continue;
                };
                let at = page_at(&other.view, m, place_on(&part.view, k, p[k]).1);
                let mut corners: Vec<P> = Vec::new();
                for q in other.seen.lines.iter().flat_map(|l| [l.0, l.1]) {
                    if near(q[m], at, NEAR) && !corners.iter().any(|c| dist(*c, q) < NEAR) {
                        corners.push(q);
                    }
                }
                // With more of them nobody knows between which two it runs.
                if let [a, b] = corners[..] {
                    out[j].push((a, b));
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::page::{Role, View};
    use super::*;
    use serde_json::{Value, json};

    fn shot(lines: &[[f64; 4]], high: f64, wide: f64) -> Value {
        let line = |[x, y, u, v]: &[f64; 4]| {
            let path = json!([{"type": "line", "a": [x, y], "b": [u, v]}]);
            json!({"source": {"tangent": false}, "pieces": [{"visibility": "visible", "path": path}]})
        };
        let lines: Vec<Value> = lines.iter().map(line).collect();
        json!({"boundary_mm": {"min": [0, 0], "max": [wide, high]}, "lines": lines})
    }

    /// A plate of 40 x 30 x 5 mm, a point for a mm. Its right side goes in by so much from half of its height on.
    fn plate(by: f64) -> Vec<Vec<Line>> {
        let front = [
            [0.0, 0.0, 40.0, 0.0],
            [40.0, 0.0, 40.0, 15.0],
            [40.0, 15.0, 40.0 - by, 30.0],
            [40.0 - by, 30.0, 0.0, 30.0],
            [0.0, 30.0, 0.0, 0.0],
        ];
        // As SolidCraft has it: the walls are in two pieces, and no line is between them.
        let mut side = vec![[0.0, 0.0, 5.0, 0.0], [0.0, 30.0, 5.0, 30.0]];
        for x in [0.0, 5.0] {
            side.extend([[x, 0.0, x, 15.0], [x, 15.0, x, 30.0]]);
        }
        let view = |x: f64, wide: f64, role: Role| {
            let on_page = [([x, 100.0], [x + wide, 130.0])];
            View {
                role,
                ..View::new(on_page.to_vec(), &[])
            }
        };
        let built = [
            Built::new(
                &shot(&front, 30.0, 40.0),
                view(100.0, 40.0, Role::Front),
                1.0,
            ),
            Built::new(&shot(&side, 30.0, 5.0), view(200.0, 5.0, Role::Right), 1.0),
        ];
        slight(&built.map(Option::unwrap))
    }

    #[test]
    fn an_edge_at_a_slight_bend_is_there_also_when_solidcraft_leaves_it_out() {
        let found = plate(1.0);
        assert!(found[0].is_empty());
        let [(a, b)] = found[1][..] else {
            panic!("{found:?}");
        };
        assert!(near(a[1], 115.0, 1e-6) && near(b[1], 115.0, 1e-6));
        assert!(near((a[0] - b[0]).abs(), 5.0, 1e-6));
    }

    #[test]
    fn without_a_bend_or_with_a_plain_one_nothing_is_added() {
        assert!(plate(0.0)[1].is_empty());
        assert!(plate(8.0)[1].is_empty());
    }
}
