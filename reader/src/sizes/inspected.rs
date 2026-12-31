//! What becomes of the numbers in circles that inspection.rs found (#366): each keeps the size beside it, the person reads how many
//! there are, and their circles are no lines of a view.
//! Provenance: original code.

use super::inspection::{ALIKE, BESIDE, Ring, gap};
use super::{Note, Size};
use crate::Page;
use crate::shapes::{Point, distance};
use std::collections::HashSet;

/// A number in a circle, and the size that stands beside it.
#[derive(Clone, Debug, PartialEq)]
pub struct Numbered {
    /// Empty: its digits are drawn as lines, and nobody has read them.
    pub number: String,
    pub centre: Point,
    pub radius: f64,
    /// The text of the size or the note that stands beside it.
    pub beside: Option<String>,
}

/// Which size or note stands beside each of them: the nearest one.
pub(super) fn pair(numbered: &mut [Numbered], sizes: &[Size], notes: &[Note]) {
    let texts = sizes.iter().map(|s| (&s.text, &s.corners));
    let texts: Vec<_> = texts
        .chain(notes.iter().map(|n| (&n.text, &n.corners)))
        .collect();
    for n in numbered {
        let ring = Ring {
            centre: n.centre,
            radius: n.radius,
            own: HashSet::new(),
        };
        let all = texts.iter().map(|(text, c)| (gap(&ring, c), text));
        let nearest = all.min_by(|a, b| a.0.total_cmp(&b.0));
        n.beside = nearest
            .filter(|(gap, _)| *gap < 2.0 * BESIDE * n.radius)
            .map(|(_, text)| (*text).clone());
    }
}

/// What the person reads about them: a sentence, and its short form in front of "taken as an inspection plan".
pub(super) fn told(plan: Option<usize>, numbered: &[Numbered]) -> Option<[String; 2]> {
    let (stand, short) = match (plan, numbered.len()) {
        (Some(n), _) => (
            format!("The numbers 1 to {n} stand in circles, each once, and were"),
            format!("The numbers 1 to {n} in circles were"),
        ),
        (None, 0) => return None,
        (None, 1) => (
            "A number stands in a circle beside a size, and was".into(),
            "A number in a circle was".into(),
        ),
        (None, n) => (
            format!("{n} numbers stand in circles beside the sizes, none twice, and were"),
            format!("{n} numbers in circles were"),
        ),
    };
    let those = if numbered.len() == 1 && plan.is_none() {
        "that"
    } else {
        "those"
    };
    Some([
        format!("{stand} taken as {those} of an inspection plan."),
        short,
    ])
}

impl Page {
    /// Leaves out the circles with the numbers of an inspection: they are no edge, no hole and no line of a view.
    pub fn without_numbers(&mut self, sizes: &super::Sizes) {
        let in_one = |points: &[Point]| {
            let holds = |n: &Numbered| {
                let on = |p: &Point| distance(*p, n.centre) < n.radius * (1.0 + ALIKE);
                points.iter().all(on)
            };
            sizes.numbered.iter().any(holds)
        };
        self.lines.retain(|(ends, _)| !in_one(ends));
        self.arcs.retain(|(a, _)| {
            let at = |k: f64| {
                let turn = a.from + a.sweep * k / 8.0;
                [
                    a.centre[0] + a.radius * turn.cos(),
                    a.centre[1] + a.radius * turn.sin(),
                ]
            };
            let points: Vec<Point> = (0..=8).map(|k| at(f64::from(k))).collect();
            !in_one(&points)
        });
    }
}
