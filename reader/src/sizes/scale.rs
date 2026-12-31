//! The scale of a page: what the lengths of its lines say, and what the title block says.
//! Provenance: port of `lengthsSay`, `off` and `weigh` in `web/page/read.js`, of this repository.

use super::Unit;
use super::assign::Done;
use super::join::{Drawn, Item};
use super::said::Said;

/// Of a length: a CAD program draws exactly.
const TIGHT: f64 = 0.006;
/// Points.
const SLIP: f64 = 0.6;

/// Is this number another one than its line is long?
pub fn is_off(value: f64, long: f64, per_point: f64) -> bool {
    (long * per_point - value).abs() > (TIGHT * value).max(SLIP * per_point)
}

/// The largest group of lengths that say the same scale. `per_point`: the true length of a point.
#[derive(Clone, Debug)]
pub struct Lines {
    pub per_point: f64,
    pub fit: usize,
    pub of: usize,
    /// The texts of those that say another one.
    pub not: Vec<String>,
}

pub fn lengths_say(items: &[Item], done: &Done, drawn: &Drawn) -> Option<Lines> {
    let mut named = Vec::new();
    let all: Vec<(f64, f64)> = done
        .iter()
        .filter(|(i, got)| !items[**i].main.reference && got.place.turn.is_none())
        .filter_map(|(i, got)| {
            let main = &items[*i].main;
            let long = drawn.length_of(main.sort, &got.place);
            let ratio = main.value.filter(|v| *v > 0.0)? / long;
            named.push(&main.text);
            Some((ratio, long))
        })
        .collect();
    let is_same = |ratio: f64, x: &(f64, f64)| (x.0 / ratio - 1.0).abs() < 0.01 + SLIP / x.1;
    let mut best: Option<(usize, f64, f64, f64)> = None;
    for (ratio, _) in &all {
        let same = |x: &&(f64, f64)| is_same(*ratio, x);
        let (mut fit, mut long, mut sum) = (0, 0.0, 0.0);
        for (r, l) in all.iter().filter(same) {
            fit += 1;
            long += l;
            sum += r * l;
        }
        if best.is_none_or(|b| fit > b.0 || (fit == b.0 && long > b.1)) {
            best = Some((fit, long, sum / long, *ratio));
        }
    }
    let of = all.len();
    best.filter(|b| b.0 >= 2 && 2 * b.0 >= of)
        .map(|(fit, _, per_point, ratio)| {
            let not = named.iter().zip(&all).filter(|(_, x)| !is_same(ratio, x));
            let not = not.map(|(text, _)| (*text).clone()).collect();
            Lines {
                per_point,
                fit,
                of,
                not,
            }
        })
}

/// Do the title block and the lengths say the same?
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    None,
    /// Only the lengths say something, or only the words.
    Lines,
    Words,
    Agree,
    Differ,
    /// Both agree when the unit is the one that is given.
    Unit,
}

/// A scale of the lines against that of the title block needs more than half of the sizes: a few numbers at wrong lines can say one
/// together (#78). On the sheets of tests/sure these were four at most. More than so many of four have to fit, or more than `FEW` in all: a
/// sheet that was printed smaller has them all, and a large detail has many.
const MOST: usize = 3;
const FEW: usize = 5;

#[derive(Clone, Debug, PartialEq)]
pub struct Scale {
    pub state: State,
    /// The unit of the drawing, or the only one with which the title block and the lengths agree. That one is a proposal: the
    /// drawing does not name it.
    pub unit: Option<Unit>,
    /// The true length of a point on the paper, by the lengths and by the words, in the unit of the drawing.
    pub per_point: Option<f64>,
    pub per_words: Option<f64>,
    /// How the title block writes it, or scales that do not agree: then none of them is taken.
    pub said: Option<String>,
    /// The same as numbers: so much on the paper for so much of the part.
    pub ratio: Option<[f64; 2]>,
    pub unsure: Vec<String>,
    /// The scales that stand at a single view, as they are written. None of them is that of the sheet.
    pub views: Vec<String>,
    /// How many sizes fit the scale of the lengths, and how many have a line.
    pub fit: usize,
    pub of: usize,
    /// The texts of those that have a line and do not fit it.
    pub not: Vec<String>,
}

impl Scale {
    /// What the title block says, when the lines say another scale, too few sizes fit that and it stands at none of the `views`.
    pub fn hardly(&self, views: &[Said]) -> Option<&str> {
        let is_lone = self.state == State::Differ
            && self.fit <= FEW
            && 4 * self.fit <= MOST * self.of
            && !views.iter().any(|v| self.is_of(v));
        self.said.as_deref().filter(|_| is_lone)
    }

    /// The same when no text says a scale: then nothing is against it, but nothing else confirms it either. `fit`: how many sizes are as
    /// long as they say. The scale itself was found with more slack, so it can have more of them. `alone`: how many numbers found no line
    /// while a line has no number. One size that does not fit does not make three others doubtful, but such a pair does: on the sheets of
    /// tests/sure no wrong scale had more than three of five sizes without one.
    pub fn is_weak(&self, fit: usize, alone: usize) -> bool {
        let of = self.of + alone;
        let few = 5 * fit <= 3 * of || alone > 0 && 4 * fit <= MOST * of;
        self.state == State::Lines && fit <= FEW && few
    }

    /// Do the lines say this scale of a view?
    fn is_of(&self, view: &Said) -> bool {
        let units = self.unit.map_or(vec![Unit::Mm, Unit::Inch], |u| vec![u]);
        let mut all = units.into_iter().map(|u| by_words(u, Some(view)));
        self.per_point
            .is_some_and(|p| all.any(|by| (p / by - 1.0).abs() < SAME))
    }
}

/// How far two scales may differ and still be one.
const SAME: f64 = 0.02;

/// The true length of a point on the paper, as the words say it.
fn by_words(unit: Unit, said: Option<&Said>) -> f64 {
    let inch = if unit == Unit::Inch { 1.0 } else { 25.4 };
    inch / 72.0 * said.map_or(1.0, |s| s.to / s.of)
}

pub fn weigh(
    said: Option<&Said>,
    unsure: Vec<String>,
    unit: Option<Unit>,
    lines: Option<&Lines>,
) -> Scale {
    let by = |u: Unit| by_words(u, said);
    let same = |u: &Unit| lines.is_some_and(|l| (l.per_point / by(*u) - 1.0).abs() < SAME);
    let mut found = unit;
    let state = match (said, lines, unit) {
        (None, None, _) => State::None,
        (None, Some(_), _) => State::Lines,
        (Some(_), None, _) => State::Words,
        (Some(_), Some(_), Some(u)) if same(&u) => State::Agree,
        (Some(_), Some(_), Some(_)) => State::Differ,
        (Some(_), Some(_), None) => {
            found = [Unit::Mm, Unit::Inch].into_iter().find(same);
            found.map_or(State::Differ, |_| State::Unit)
        }
    };
    Scale {
        state,
        unit: found,
        per_point: lines.map(|l| l.per_point),
        per_words: said.and(found).map(by),
        said: said.map(|s| s.text.clone()),
        ratio: said.map(|s| [s.of, s.to]),
        unsure,
        views: Vec::new(),
        fit: lines.map_or(0, |l| l.fit),
        of: lines.map_or(0, |l| l.of),
        not: lines.map_or_else(Vec::new, |l| l.not.clone()),
    }
}
