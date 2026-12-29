//! A note about a chamfer, `2 X 45°`, `C2` or `2 X 2` (#104): it gives both lengths of the slanted edges that are drawn that
//! large. How many it is for has to fit what the views show; another angle and other words stay a note.
//! Provenance: original code; plane geometry.

use super::counts::is_places;
use super::lack::Open;
use super::mouths::{Mouth, Rims, Slant, plain, rims};
use super::num::Num;
use super::page::{Line, View, near};
use super::places::Solver;
use super::{Given, Res, stop};
use crate::file::{About, Dimension, File, Kind};
use crate::number::{LEAST, decimal_of};
use std::collections::BTreeSet;

pub const OTHER_COUNT: &str =
    "a note about a chamfer that counts more or fewer edges than the views show";

pub const LONG_OR_MANY: &str =
    "a note about a chamfer that says how long it is or how many there are";

/// Points: how much longer or shorter than its size a leg may be drawn.
const OFF: f64 = 0.3;
/// Points: a shorter leg is too small to tell its two ends apart.
const SMALL: f64 = 1.0;

/// What the note says.
#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    /// The length of a leg.
    pub text: String,
    pub value: f64,
    pub count: Option<u32>,
    pub typical: bool,
    /// `2X 45°`: the number can be the length, or how many edges have 45°.
    pub either: bool,
    /// `2 X 2`: it can be two sizes, of an undercut or a pocket.
    pub pair: bool,
    /// `.06 X .060`: which of the two says how many decimals it has?
    pub unlike: bool,
}

/// Why a [`Said::pair`] is not sure, in the words of the page (web/page/read-words.js).
pub const TWO_SIZES: &str = "It can be a chamfer, or two sizes.";

/// `4X`, `4 X`, `4 PLACES`, and CHAMFER, which says nothing new. None for anything else.
fn count_in(text: &str) -> Option<(Option<u32>, bool)> {
    let (mut count, mut typical) = (None, false);
    let mut words = text.split_whitespace().peekable();
    while let Some(word) = words.next() {
        match word.trim_end_matches('.') {
            "CHAMFER" | "CHAMFERS" | "CHAM" => continue,
            "TYP" | "TYPICAL" => {
                typical = true;
                continue;
            }
            _ => {}
        }
        let digits = word.strip_suffix('X').unwrap_or(word);
        let marked = digits != word || words.next_if(|w| *w == "X" || is_places(w)).is_some();
        let n = digits
            .parse()
            .ok()
            .filter(|n| marked && (1..100).contains(n))?;
        if count.replace(n).is_some() {
            return None;
        }
    }
    Some((count, typical))
}

/// `C2`, `C 2` and `2 X 2` as `2 X 45°`, and for the last of them whether its two numbers have other decimals. Any other text
/// stays as it is.
fn with_angle(text: String) -> (String, Option<bool>) {
    if text.contains("45°") {
        return (text, None);
    }
    let decimals = |n: &str| n.split_once('.').map_or(0, |(_, behind)| behind.len());
    let is_digit = |c: char| c.is_ascii_digit() || c == '.';
    // The number that a text begins with, and what follows, when that is apart from it.
    let number = |t: &str| {
        let (n, more) = t.split_at(t.find(|c| !is_digit(c)).unwrap_or(t.len()));
        let apart = more.is_empty() || more.starts_with(char::is_whitespace);
        apart.then(|| (n.to_string(), more.to_string()))
    };
    let after_c = |(i, _): (usize, &str)| {
        let before = &text[..i];
        let (n, more) = number(text[i + 1..].trim_start())?;
        let starts = before.is_empty() || before.ends_with(char::is_whitespace);
        (starts && decimal_of(&n).is_some()).then(|| format!("{before}{n} X 45°{more}"))
    };
    let twice = || {
        let (before, after) = text.rsplit_once('X')?;
        let (second, more) = number(after.trim_start())?;
        let first = before.trim_end();
        let first = &first[first.trim_end_matches(is_digit).len()..];
        let leg = decimal_of(first)?;
        let blank = &after[..after.len() - after.trim_start().len()];
        let unlike = decimals(first) != decimals(&second);
        (decimal_of(&second) == Some(leg)).then(|| (format!("{before}X{blank}45°{more}"), unlike))
    };
    if let Some(short) = text.match_indices('C').find_map(after_c) {
        return (short, None);
    }
    twice().map_or((text, None), |(both, unlike)| (both, Some(unlike)))
}

/// What a note of the file says about a chamfer, when it is about one.
pub fn note(d: &Dimension) -> Option<Said> {
    let about = matches!(d.about, None | Some(About::Other));
    let text = d.text.as_deref().filter(|_| about && d.kind == Kind::Note);
    text.and_then(said)
}

/// Reads the note; None when it is about something else or says more than this.
pub fn said(text: &str) -> Option<Said> {
    let text = text.to_uppercase().replace('×', "X").replace(',', ".");
    let text = text.replace(" DEG", "°").replace("45 °", "45°");
    let (text, twice) = with_angle(text);
    let (before, after) = text.split_once("45°")?;
    let number = before.trim_end().strip_suffix('X')?;
    // A count stands close to its X and away from what it counts. `2x45°` and `2 X 45°` are lengths.
    let as_count =
        before.ends_with(char::is_whitespace) && number.ends_with(|c: char| c.is_ascii_digit());
    let leg = number.trim_end();
    let start = leg.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
    let (own, typical) = count_in(start)?;
    let (more, also) = count_in(after)?;
    let leg = &leg[start.len()..];
    if own.is_some() && more.is_some() {
        return None;
    }
    Some(Said {
        text: leg.into(),
        value: decimal_of(leg).filter(|v| *v >= LEAST)?,
        count: own.or(more),
        typical: typical || also,
        either: as_count && own.or(more).is_none() && leg.chars().all(|c| c.is_ascii_digit()),
        pair: twice.is_some() && !text.contains("CHAM"),
        unlike: twice == Some(true),
    })
}

/// A slanted edge that is one of the chamfer of this size.
#[derive(Clone)]
pub struct Edge {
    pub view: usize,
    pub line: Line,
    pub leg: Num,
}

#[derive(Default)]
pub struct Chamfers {
    pub sizes: Vec<Given>,
    pub said: Vec<(usize, Said)>,
    pub edges: Vec<Edge>,
    /// Those around the mouth of a hole. The views are without them now.
    pub rims: Vec<Rims>,
    pub mouths: Vec<Mouth>,
    pub told: Vec<String>,
}

/// The edges at half a right angle, with the length of a leg in points. `side`: the side view of a turned part, whose lower
/// half shows each edge once more.
fn slanted(views: &[View], side: Option<usize>) -> Vec<Slant> {
    let mut out = Vec::new();
    for (i, v) in views.iter().enumerate() {
        let middle = (v.y0 + v.y1) / 2.0;
        for (a, b) in &v.lines {
            let legs = [0, 1].map(|k| (a[k] - b[k]).abs());
            let half = side.is_none_or(|s| s == i && a[1].max(b[1]) < middle);
            if half && legs[0] > SMALL && near(legs[0], legs[1], OFF) {
                out.push((i, (*a, *b), (legs[0] + legs[1]) / 2.0));
            }
        }
    }
    out
}

/// What the notes about chamfers give. `scale`: how many mm of the part a point of the page is; it only says which edges are
/// meant.
pub fn chamfers(
    file: &File,
    skip: &BTreeSet<usize>,
    views: &mut [View],
    side: Option<usize>,
    scale: Option<f64>,
) -> Res<Chamfers> {
    let mut out = Chamfers::default();
    let (Some(scale), Some(unit)) = (scale, file.drawing.unit) else {
        return Ok(out);
    };
    let slanted = slanted(views, side);
    let around = match side {
        Some(_) => Vec::new(),
        None => rims(views, &slanted),
    };
    let mut taken: Vec<(usize, usize)> = Vec::new();
    let all = file.dimensions.iter().enumerate();
    let all = all.filter(|(size, _)| !skip.contains(size));
    let mut notes: Vec<_> = all
        .filter_map(|(size, d)| Some((size, d, note(d)?)))
        .collect();
    // What can be something else comes last: it gives only what no other note gives.
    notes.sort_by_key(|(_, _, note)| note.pair);
    for (size, d, note) in notes {
        let leg = note.value * unit.factor();
        let mine = |i: &usize| near(slanted[*i].2, leg / scale, OFF);
        let mine: Vec<usize> = (0..slanted.len()).filter(mine).collect();
        if mine.is_empty() {
            continue; // It stays a note, and an edge without a size stays a question.
        }
        // Two slanted edges of a section are one around the mouth of a hole, and the view of the holes says how many.
        let (round, mine): (Vec<usize>, Vec<usize>) =
            (mine.into_iter()).partition(|i| around.iter().any(|r| r.has(*i)));
        let own = around.iter().filter(|r| round.iter().any(|i| r.has(*i)));
        let own: Vec<Rims> = own.cloned().collect();
        let holes: usize = own.iter().map(|r| r.centres.len()).sum();
        let many = mine.len() + holes;
        let field = d.count as u32;
        let count = note.count.unwrap_or(field);
        let clear = field == 1 || field == count;
        let fits = clear && (note.typical && count == 1 || count as usize == many);
        let is = |i: &usize| mine.contains(i) || round.contains(i);
        let other = taken.iter().find(|t| is(&t.0));
        if note.pair && (other.is_some() || !fits && !note.either) {
            continue;
        }
        let name = format!("{{{size}}}");
        if !d.confirmed {
            return Err(stop("a size that nobody has confirmed", &name));
        }
        if note.either {
            return Err(stop(LONG_OR_MANY, &name));
        }
        if let Some((_, other)) = other {
            let both = format!("{{{other}}} and {name}");
            return Err(stop("two notes about one chamfer", &both));
        }
        if !fits {
            let about = format!("{name}: {count}, and the views show {many}");
            let mut why = stop(OTHER_COUNT, &about);
            if note.count.is_none() && count == 1 && many > 1 {
                let its = mine.iter().chain(&round).map(|i| slanted[*i].0);
                let views: BTreeSet<usize> = its.collect();
                let views = views.into_iter().collect();
                why.open = Some(Box::new(Open::Chamfers { size, many, views }));
            }
            return Err(why);
        }
        match mine.len() {
            0 => {}
            1 => out.told.push(format!(
                "{name} is both lengths of the one slanted edge that is drawn this large"
            )),
            n => out.told.push(format!(
                "{name} counts for the {n} slanted edges that are drawn this large"
            )),
        }
        if holes > 0 {
            let what = match holes {
                1 => "the mouth of the one hole".to_string(),
                n => format!("the mouths of the {n} holes"),
            };
            out.told.push(format!(
                "{name} is both lengths of the chamfer around {what} that is drawn with one this large"
            ));
        }
        let leg = Num::size(size, leg);
        out.mouths.extend(own.iter().flat_map(|r| r.mouths(&leg)));
        out.rims.extend(own);
        taken.extend(round.into_iter().map(|i| (i, size)));
        for i in mine {
            taken.push((i, size));
            out.edges.push(Edge {
                view: slanted[i].0,
                line: slanted[i].1,
                leg: leg.clone(),
            });
        }
        out.sizes.push(Given {
            value: leg.value,
            ..Given::new(size, Kind::Length)
        });
        out.said.push((size, note));
    }
    plain(views, &out.rims, &slanted);
    Ok(out)
}

impl Edge {
    /// Tells the solver how far the two ends are apart along these of the paper's ways.
    pub fn step(&self, solver: &mut Solver, ways: &[usize]) {
        let (a, b) = self.line;
        for &k in ways {
            let (axis, from) = solver.on(self.view, k, a[k]);
            let (_, to) = solver.on(self.view, k, b[k]);
            let sign = if to > from { 1.0 } else { -1.0 };
            solver.step(axis, from, to, self.leg.times(sign));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_about_a_chamfer_says_how_long_and_how_many() {
        for (text, leg, count, typical) in [
            ("2 X 45°", "2", None, false),
            (".030 X 45° TYP", ".030", None, true),
            ("2X 0.5 x 45°", "0.5", Some(2), false),
            ("2 X 1 X 45°", "1", Some(2), false),
            ("1,5×45°", "1.5", None, false),
            (".06 X 45° CHAMFER 4 PLACES", ".06", Some(4), false),
            ("4 PLCS 1 X 45 DEG", "1", Some(4), false),
            ("C2", "2", None, false),
            ("c 0,5 typ", "0.5", None, true),
            ("4X C1.5", "1.5", Some(4), false),
            ("CHAM C2 4 PLACES", "2", Some(4), false),
            ("2 X 2", "2", None, false),
            (".06×.060 TYP", ".06", None, true),
            ("2X 1 x 1", "1", Some(2), false),
            ("2 X 2 X 2", "2", Some(2), false),
        ] {
            let got = said(text).unwrap();
            assert_eq!(
                (got.text.as_str(), got.count, got.typical),
                (leg, count, typical),
                "{text}"
            );
        }
        for (text, either) in [
            ("2X 45°", true),
            ("2X 45° TYP", true),
            ("2 X 45°", false),
            ("2X45°", false),
            (".5X 45°", false),
            ("2X 1X 45°", false),
            ("2X 45° 4 PLACES", false),
            ("2X 2", true),
            ("2 X 2", false),
            ("2X2", false),
            ("C2", false),
        ] {
            assert_eq!(said(text).unwrap().either, either, "{text}");
        }
        for (text, pair) in [
            ("2 X 2", true),
            ("4X .25 X .25 TYP", true),
            ("CHAMFER 2 X 2", false),
            ("2 X 45°", false),
            ("C2", false),
        ] {
            let got = said(text).map(|s| s.pair);
            assert_eq!(got, Some(pair), "{text}");
        }
        for (text, unlike) in [(".06×.060", true), (".06 X .06", false), ("2 X 2.0", true)] {
            assert_eq!(said(text).unwrap().unlike, unlike, "{text}");
        }
        for text in [
            "2 X 30°",
            "45°",
            "X 45°",
            "1 1/2 X 45°",
            "2 X 45° BOTH ENDS",
            "2X 1 X 45° 4 PLACES",
            "M6 X 45°",
            "BREAK EDGES 0.2 X 45° MAX",
            "C",
            "C2 STEEL",
            "SEC C2",
            "4X 2X C2",
            "2 X 3",
            "2 X 2 DEEP",
            "2 X 2°",
            "M2 X 2",
            "1/2 X 2",
        ] {
            assert_eq!(said(text), None, "{text}");
        }
    }
}
