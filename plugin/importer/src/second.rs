//! The second look at a picture (#360), with its views alone in the pen of the edges: it is taken only when it loses no view that the first
//! look had, and what it leaves out is said. Decision: docs/decisions/360-one-or-several.md.
//! Provenance: original code; which lines lose the pen of the edges, `reader/src/views_alone.rs` says.

use crate::Opened;
use crate::tried::STOP;
use pdf2sc_plugin::build::frame::place;
use pdf2sc_plugin::sketches::Sketches;
use pdf2sc_reader::shapes::{is_letter, line_up};

type Bounds = [f64; 4];

/// The first row about small shapes of the first look that are no views in the second one.
pub const LEFT_OUT: &str = "Left out: small shapes that are in line with no view";

/// So much of a view is still there when it is the same one. Without the lines of its sizes a view is smaller than it was.
const STILL: f64 = 0.5;

/// How one way through the page ended.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum End {
    Part,
    /// All of it was understood, and SolidCraft made another shape: no other look at the page helps.
    Another,
    NoPart,
    /// This look lacks a view that the one before had.
    Lost,
}

pub struct Way {
    pub opened: Opened,
    pub end: End,
    /// The views, when there is no part.
    pub sketches: Option<Sketches>,
}

impl Way {
    pub fn lost() -> Self {
        let (design, report) = (String::new(), serde_json::Value::Null);
        Way {
            opened: Opened { design, report },
            end: End::Lost,
            sketches: None,
        }
    }
}

/// Which look at the page it is.
#[derive(Clone, Copy, Default)]
pub struct Look<'a> {
    /// How many lines of it were taken out of the pen of the edges.
    pub taken: usize,
    /// The views that the look before had.
    pub before: Option<&'a Sketches>,
}

fn area(b: &Bounds) -> f64 {
    (b[2] - b[0]).max(0.0) * (b[3] - b[1]).max(0.0)
}

fn both(a: &Bounds, b: &Bounds) -> f64 {
    area(&[
        a[0].max(b[0]),
        a[1].max(b[1]),
        a[2].min(b[2]),
        a[3].min(b[3]),
    ])
}

/// How many pairs of these views stand in line.
fn pairs(all: &[Bounds]) -> usize {
    let after = |(i, a): (usize, &Bounds)| all[i + 1..].iter().filter(|b| line_up(a, b)).count();
    all.iter().enumerate().map(after).sum()
}

/// The shapes of the look before that are not in this one: small ones in line with nothing, which are no views. None when it lacks a
/// view, or when two views that were in line are not any more.
fn gone(before: &[Bounds], now: &[Bounds]) -> Option<Vec<Bounds>> {
    let is_there = |b: &Bounds| {
        let still: f64 = now.iter().map(|n| both(b, n)).sum();
        still >= STILL * area(b)
    };
    let gone: Vec<Bounds> = before.iter().filter(|b| !is_there(b)).copied().collect();
    let is_mark = |b: &Bounds| is_letter(b) && !before.iter().any(|o| line_up(o, b));
    (gone.iter().all(is_mark) && pairs(now) >= pairs(before)).then_some(gone)
}

impl Look<'_> {
    /// The row about what this look leaves out. None: it lacks a view that the look before had.
    pub fn left_out(&self, now: Option<&Sketches>, page: Bounds) -> Option<Option<[String; 2]>> {
        let Some(before) = self.before else {
            return Some(None);
        };
        let now = now.map(Sketches::boxes).unwrap_or_default();
        let gone = gone(&before.boxes(), &now)?;
        // As small as a letter: how large they are is not worth a word.
        let at = |b: &Bounds| {
            let all = place(*b, page);
            all.split(", <").next().map_or(all.clone(), String::from)
        };
        let places: Vec<String> = gone.iter().map(at).collect();
        Some((!gone.is_empty()).then(|| {
            let more = format!(
                "They stand {}. If one of them is a view, open the picture again with \"{STOP}\": then each of them is a sketch.",
                places.join("; ")
            );
            [LEFT_OUT.into(), more]
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRONT: Bounds = [100.0, 100.0, 300.0, 200.0];
    const SIDE: Bounds = [360.0, 100.0, 410.0, 200.0];
    const LETTER: Bounds = [500.0, 300.0, 504.0, 305.0];

    #[test]
    fn a_look_that_loses_a_view_is_none() {
        assert_eq!(gone(&[FRONT, SIDE], &[FRONT]), None);
        assert_eq!(gone(&[FRONT, SIDE], &[]), None);
        // A view that was there with the lines of a size is the same one without them.
        let with_a_size = [100.0, 60.0, 300.0, 200.0];
        assert_eq!(gone(&[with_a_size], &[FRONT, SIDE]), Some(vec![]));
    }

    #[test]
    fn a_view_that_is_not_in_line_any_more_counts_as_lost() {
        let shorter = [360.0, 110.0, 410.0, 200.0];
        assert_eq!(gone(&[FRONT, SIDE], &[FRONT, shorter]), None);
    }

    /// A thin plate from its side is as small as a letter, and it stands in line.
    #[test]
    fn a_letter_goes_and_is_told_and_a_thin_view_in_line_is_no_letter() {
        assert_eq!(
            gone(&[FRONT, SIDE, LETTER], &[FRONT, SIDE]),
            Some(vec![LETTER])
        );
        let thin = [100.0, 250.0, 300.0, 254.0];
        assert_eq!(gone(&[FRONT, thin], &[FRONT]), None);
    }

    #[test]
    fn two_pieces_that_became_one_view_are_still_there() {
        let pieces = [[100.0, 100.0, 180.0, 200.0], [184.0, 100.0, 300.0, 200.0]];
        // The pieces stood in line with each other, and now there is one view.
        assert_eq!(gone(&pieces, &[FRONT, SIDE]), Some(vec![]));
    }
}
