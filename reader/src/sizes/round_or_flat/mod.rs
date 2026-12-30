//! A size across a view, whose number has no sign: is it a length, or the diameter of a round part that is seen from its side (#301)?
//! Facts that agree make it a diameter. Few facts, or facts against each other, are a question. Nothing is guessed in silence.
//! What each fact is worth, and why: docs/decisions/301-round-or-flat.md.
//! Provenance: original code.

mod body;
mod facts;
mod lines;
mod rows;
mod words;

use super::arrows::Arrows;
use super::doubt::{Doubt, Word};
use super::finish::points_of;
use super::geometry::{Area, box_of, dot, grown, holds};
use super::ground::Ground;
use super::join::{Drawn, Place};
use super::leaders::leaders_of;
use super::reading::About;
use super::run::Run;
use super::{Kind, Note, Size};
use crate::shapes::Point;
use body::{Body, body_of, ends_of, reach};
use facts::{Facts, Sheet, facts_of, is_next, round_between};
use rows::Rows;
use std::collections::HashSet;
use std::fmt;
use words::{is_not_round, words_of};

/// So many points make a diameter. It still says that its sign is missing.
const SURE: u32 = 3;
/// Different ways of the dimension lines on a page. More are asked about: such a page has slanted views all over.
const WAYS: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    /// Nothing says that it is round, or its end shows that it is flat.
    Length,
    Diameter,
    Ask,
}

impl Facts {
    /// A round of this width in line with it counts twice: it shows the very piece. All others can also stand on a part with a
    /// square or a hexagon at its end.
    fn points(self) -> u32 {
        let one = [
            self.axis,
            self.circle,
            self.circle,
            self.end_view && !self.circle,
            self.beside,
            self.thread,
        ];
        let sum = one.into_iter().filter(|f| *f).count();
        // The words are about the whole sheet: alone they do not say which of its sizes they mean.
        let sum = sum + usize::from(self.word && (sum > 0 || self.even));
        u32::try_from(sum.saturating_sub(usize::from(self.hole))).unwrap_or(0)
    }

    fn verdict(self, body: &Body) -> Verdict {
        let points = self.points();
        let is_slot = body.inside.is_some() && !body.hidden && !body.cut;
        if self.lengthwise {
            Verdict::Length
        } else if self.flat_end || self.flat || is_slot {
            // Two flat sides at the end say it for sure, unless there is a round of the same width too.
            let differ = self.circle && points >= SURE;
            let against = differ || (points >= SURE && !self.flat_end && !is_slot);
            if against {
                Verdict::Ask
            } else {
                Verdict::Length
            }
        } else if points >= SURE && !self.flat_in_line {
            Verdict::Diameter
        } else if points > 0 || self.even {
            Verdict::Ask
        } else {
            Verdict::Length
        }
    }

    /// Why it is a diameter, for the person.
    fn why(self) -> String {
        let all = [
            (self.circle, "a round just as wide is drawn in line with it"),
            (self.axis, "a centre line runs through its middle"),
            (
                self.end_view && !self.circle,
                "the view of its end is round",
            ),
            (self.beside, "the next step is one"),
            (self.thread, "a thread is on the same middle"),
            (self.word, "the sheet says that the part is turned"),
        ];
        let all: Vec<&str> = all.into_iter().filter(|f| f.0).map(|f| f.1).collect();
        all.join(", and ")
    }
}

/// A length that is read as a diameter. Its sign is missing all the same, so it has the question too.
#[derive(Clone, Debug, PartialEq)]
pub struct AsDiameter {
    /// The facts that say so.
    pub why: String,
    /// The two ends of the length, for a person who says that it is one.
    pub ends: [Point; 2],
}

impl fmt::Display for AsDiameter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "No \u{d8} stands before this number. It was read as a diameter, because {}. Look whether it is one.",
            self.why
        )
    }
}

/// The page around the sizes.
struct Around<'a> {
    ground: &'a Ground,
    drawn: &'a Drawn,
    runs: &'a [Run],
    notes: &'a [Note],
}

/// Where the arrows point whose lines come from a thread.
fn threads(page: &Around) -> Vec<Point> {
    let threads = page.notes.iter().filter(|n| n.about == About::Thread);
    let boxes: Vec<Area> = threads.map(|n| grown(box_of(&n.corners), 9.0)).collect();
    if boxes.is_empty() {
        return Vec::new();
    }
    let arrows: &Arrows = &page.drawn.arrows;
    let paired: HashSet<usize> = page.drawn.pairs.iter().flat_map(|d| d.of).collect();
    let free = arrows
        .all
        .iter()
        .enumerate()
        .filter(|(i, _)| !paired.contains(i));
    let from_a_thread = |path: &Vec<Point>| {
        let end = path.last();
        end.is_some_and(|e| boxes.iter().any(|b| holds(*b, *e, 0.0)))
    };
    free.filter(|(_, a)| {
        leaders_of(page.ground, &arrows.ends, a)
            .iter()
            .any(from_a_thread)
    })
    .map(|(_, a)| a.tip)
    .collect()
}

fn is_open(size: &Size) -> bool {
    let says = |d: &Doubt| {
        matches!(
            d,
            Doubt::Word(Word::Square) | Doubt::Chamfer(_) | Doubt::Unread(_) | Doubt::Strange
        )
    };
    size.kind == Kind::Length
        && size.value.is_some()
        && !size.doubts.iter().any(says)
        && !is_not_round(&size.text)
        && !size.words.iter().any(|w| is_not_round(w))
}

fn place_at(pair: usize) -> Place {
    Place {
        pair: Some(pair),
        circle: None,
        leader: None,
        turn: None,
    }
}

/// Looks at each length once more. `pairs`: the dimension at each size, in their order. A page with too many lines for it keeps its
/// sizes: nothing was looked at there, so each length asks.
pub fn round_or_flat(
    sizes: &mut [Size],
    pairs: &[Option<usize>],
    page: (&Ground, &Drawn, &[Run], &[Note]),
) {
    let mut looked_at = sizes.to_vec();
    if page
        .0
        .work
        .is_done_in_time(|| look(&mut looked_at, pairs, page))
    {
        sizes.clone_from_slice(&looked_at);
        return;
    }
    let all = sizes.iter_mut().zip(pairs);
    all.filter(|(s, pair)| pair.is_some() && is_open(s))
        .for_each(|(s, _)| ask(s));
}

fn look(
    sizes: &mut [Size],
    pairs: &[Option<usize>],
    (ground, drawn, runs, notes): (&Ground, &Drawn, &[Run], &[Note]),
) {
    let page = &Around {
        ground,
        drawn,
        runs,
        notes,
    };
    let any = sizes
        .iter()
        .zip(pairs)
        .any(|(s, p)| p.is_some() && is_open(s));
    if !any {
        return;
    }
    let has_sign = |s: &Size| s.kind == Kind::Diameter && !s.doubts.contains(&Doubt::NoSign);
    let signed: Vec<bool> = sizes.iter().map(has_sign).collect();
    let aside = lines::aside(ground, &drawn.arrows);
    let words = words_of(page.runs.iter().map(|r| r.text.as_str()));
    let threads = threads(page);
    let mut unseen = Vec::new();
    let mut ways: Vec<(Rows, Vec<(usize, usize)>)> = Vec::new();
    for (i, size) in sizes.iter().enumerate() {
        let Some(pair) = pairs[i] else { continue };
        if !is_open(size) && !signed[i] {
            continue;
        }
        let way = drawn.pairs[pair].way;
        let own = ways
            .iter_mut()
            .find(|(r, _)| dot(r.way, way).abs() > 0.99999);
        if let Some((_, list)) = own {
            list.push((i, pair));
        } else if ways.len() < WAYS {
            ways.push((Rows::new(ground, way, &aside), vec![(i, pair)]));
        } else if is_open(size) {
            unseen.push(i);
        }
    }
    // Nothing was looked at there, so nothing is said without a question.
    for i in unseen {
        ask(&mut sizes[i]);
    }
    for (rows, list) in &ways {
        let sheet = Sheet {
            ground,
            rows,
            aside: &aside,
            circles: &drawn.circles,
            words,
            threads: &threads,
        };
        let bodies: Vec<Option<Body>> = list
            .iter()
            .map(|(_, pair)| body_of(rows, ground, &aside, &drawn.pairs[*pair]))
            .collect();
        let mut facts: Vec<Option<Facts>> = Vec::new();
        for (&(i, pair), body) in list.iter().zip(&bodies) {
            ground.work.add(ground.lines.len() + drawn.circles.len());
            if ground.work.is_too_much() {
                // Nothing of this is used then.
                return;
            }
            let body = body.as_ref().filter(|_| is_open(&sizes[i]));
            facts.push(body.map(|b| facts_of(&sheet, b)));
            let (u, v) = ends_of(rows, &drawn.pairs[pair]);
            if is_open(&sizes[i]) && body.is_none() && round_between(&sheet, u, reach(rows, u, v)) {
                // Whether the round has no other size, only the builder knows: it takes the length for it then, and says so.
                ask(&mut sizes[i]);
            }
        }
        // A step that has its sign speaks for its neighbours, and so does one that a round in line with it shows to be a diameter.
        let mut round: Vec<bool> = list.iter().map(|(i, _)| signed[*i]).collect();
        let shown = |f: &Option<Facts>, b: &Option<Body>| {
            let both = f.zip(b.as_ref());
            both.is_some_and(|(f, b)| f.circle && f.verdict(b) == Verdict::Diameter)
        };
        for (r, (f, b)) in round.iter_mut().zip(facts.iter().zip(&bodies)) {
            *r |= shown(f, b);
        }
        for (n, &(i, pair)) in list.iter().enumerate() {
            let (Some(mut facts), Some(body)) = (facts[n], &bodies[n]) else {
                continue;
            };
            let mut others = bodies.iter().zip(&round).enumerate();
            facts.beside = others.any(|(k, (other, round))| {
                let next = |o: &Body| o.is_outline() && is_next(o, body);
                k != n && *round && other.as_ref().is_some_and(next)
            });
            match facts.verdict(body) {
                Verdict::Length => {}
                Verdict::Ask => ask(&mut sizes[i]),
                Verdict::Diameter => make_round(&mut sizes[i], pair, page, facts.why()),
            }
        }
    }
}

fn ask(size: &mut Size) {
    size.others.push(format!("\u{d8}{}", size.text));
    size.doubts.push(Doubt::LengthOrDiameter);
}

fn make_round(size: &mut Size, pair: usize, page: &Around, why: String) {
    let points = points_of(Kind::Diameter, &place_at(pair), page.drawn, page.ground);
    let (&[p, q], false) = (size.points.as_slice(), points.is_empty()) else {
        // Not all of it is on the page.
        ask(size);
        return;
    };
    size.kind = Kind::Diameter;
    size.points = points;
    size.text.insert(0, '\u{d8}');
    let ends = [p, q];
    size.doubts
        .push(Doubt::AsDiameter(AsDiameter { why, ends }));
}
