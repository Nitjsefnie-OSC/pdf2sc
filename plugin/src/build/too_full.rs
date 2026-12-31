//! What the lines are that make a sheet too full for the builder (#367): how many, of which kind most of them are, and where most stand.
//! They are counted when all that is no edge of a view is gone, so that the person looks at the right place.
//! Provenance: original code.

use super::frame::place;
use super::heaps::{Heap, heaps};
use super::page::{Bounds, Group, Line, MOST, TOO_MANY, dist};
use super::{Res, stop};

/// Points: a shorter stroke is one of a letter, of a logo or of a curve in pieces.
const SHORT: f64 = 8.0;

/// Stops when more lines or rounds are left than a simple part has. The limit is for the time and the memory that they take.
pub fn not_too_full(outline: &Group, page: Bounds) -> Res<()> {
    let (lines, rounds) = (outline.lines.len(), outline.arcs.len());
    if lines <= MOST && rounds <= MOST / 4 {
        return Ok(());
    }
    let is_slanted = |(a, b): &&Line| (0..2).all(|k| (a[k] - b[k]).abs() > 0.05);
    let short = outline.lines.iter().filter(|(a, b)| dist(*a, *b) < SHORT);
    let short = short.count();
    let slanted = outline.lines.iter().filter(is_slanted).count();
    let kind = if rounds > lines {
        "most of them are rounds, as in a pattern of many holes".into()
    } else if 2 * short > lines {
        format!("{short} of them are short strokes, as in letters, a logo or a shaded picture")
    } else if 2 * slanted > lines {
        format!("{slanted} of them run aslant, as hatching does")
    } else {
        "most of them are long and straight, as in a table".into()
    };
    let all = heaps(outline);
    // Where most of them stand, if they stand in one place.
    let fullest = all.iter().find(|h| 2 * h.many() > lines + rounds);
    let at = fullest.map(|h: &Heap| format!("; {} stand {}", h.many(), place(h.bounds, page)));
    let about = format!(
        "without the frame of the sheet and the turns of threads it still has {lines} lines and {rounds} rounds, and {kind}{}",
        at.unwrap_or_default()
    );
    Err(stop(TOO_MANY, &about))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: Bounds = [0.0, 0.0, 800.0, 600.0];

    fn said(lines: Vec<Line>) -> Option<String> {
        let group = Group {
            lines,
            ..Group::default()
        };
        not_too_full(&group, PAGE).err().map(|why| why.about)
    }

    fn rows(many: usize, by: [f64; 2]) -> Vec<Line> {
        let at = |i: usize| [100.0 + (i % 50) as f64, 200.0 + 0.5 * (i / 50) as f64];
        let line = |i: usize| (at(i), [at(i)[0] + by[0], at(i)[1] + by[1]]);
        (0..many).map(line).collect()
    }

    #[test]
    fn a_sheet_with_few_lines_goes_on() {
        assert_eq!(said(rows(MOST, [2.0, 1.0])), None);
    }

    #[test]
    fn what_the_lines_are_and_where_is_said() {
        for (by, kind) in [
            ([2.0, 1.0], "short strokes"),
            ([20.0, 20.0], "hatching"),
            ([20.0, 0.0], "a table"),
        ] {
            let text = said(rows(MOST + 100, by)).unwrap_or_default();
            assert!(text.contains(kind), "{text}");
            assert!(text.contains("1600 lines and 0 rounds"), "{text}");
            assert!(text.contains("; 1600 stand "), "{text}");
        }
    }
}
