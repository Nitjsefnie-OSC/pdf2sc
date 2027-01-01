//! Lines that are drawn as single strokes, and what the reader makes of them. Original code.

use super::with;

/// The outline of a part that the strokes do not touch: it says which pen is the heavy one.
const PART: &str = "1.02 w 20 120 400 200 re S 0.72 w\n";

/// The thin lines of a page: how many, and those that are dashed, as "dash" or "chain" with both ends.
pub fn thin(content: &str) -> (usize, Vec<(&'static str, [f64; 4])>) {
    let page = with(&format!("{PART}{content}")).read().unwrap();
    let (mut whole, mut rows) = (0, Vec::new());
    for kind in page.linework(None).unwrap() {
        if kind.dash != "none" {
            rows.extend(kind.lines.iter().map(|line| (kind.dash, *line)));
        } else if kind.width < 1.0 {
            whole += kind.lines.len();
        }
    }
    (whole, rows)
}

pub fn path(points: &[[f64; 2]]) -> String {
    let way = points.iter().enumerate();
    let way = way.map(|(i, [x, y])| format!("{x} {y} {} ", if i == 0 { "m" } else { "l" }));
    way.collect::<String>() + "S\n"
}
