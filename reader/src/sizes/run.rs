//! Puts the texts of a page together as a person sees them: pieces on one line, and the signs that are drawn beside them.
//! Provenance: port of `runsOf`, `join`, `append`, `cells` and `posts` in `web/page/read-texts.js`, of this repository.

use super::boxes::{Frame, frame};
use super::brackets::{Bracket, ring, set_aside};
use super::geometry::{Area, box_of};
use super::ground::Ground;
use super::level::{cut, zeros};
use super::sign::{AWAY, Sign, sign_in};
use super::slanted::{slanted, stays_apart};
use super::stack::stack;
use super::words::{is_number, lone_letters, sign_before};
use crate::shapes::Point;

/// One of the texts that a run was put together from.
#[derive(Clone, Debug)]
pub struct Piece {
    pub text: String,
    pub x0: f64,
    pub x1: f64,
    pub size: f64,
    pub from: Vec<usize>,
}

impl Piece {
    pub fn of(r: &Run) -> Self {
        Self {
            text: r.text.clone(),
            x0: r.x0,
            x1: r.x1,
            size: r.size,
            from: r.from.clone(),
        }
    }
}

/// A row of letters with its own axes: x along the letters, y up.
#[derive(Clone, Debug)]
pub struct Run {
    pub text: String,
    pub along: Point,
    pub size: f64,
    pub x0: f64,
    pub x1: f64,
    pub y: f64,
    pub low: f64,
    pub high: f64,
    /// Which of the texts of the page are in it.
    pub from: Vec<usize>,
    /// Something is drawn before it that is not known.
    pub odd: bool,
    pub frame: Option<Frame>,
    pub bracket: Option<Bracket>,
    /// Two limits that stand above each other behind it, and how high it is without them.
    pub limits: Option<[String; 2]>,
    pub row: Option<[f64; 2]>,
    pub stacked: bool,
    /// A line runs through the bar of its fraction.
    pub crossed: bool,
    /// The two limits of one size, the upper one first.
    pub pair: Option<[String; 2]>,
    /// What stands behind its limits.
    pub after: Option<String>,
    /// Other numbers close to it, which can be limits of the same size.
    pub vague: Vec<String>,
    /// Empty: it is one text.
    pub pieces: Vec<Piece>,
    /// The row that it was cut from.
    pub whole: Option<String>,
    /// A 0 at a limit: never a size.
    pub nil: bool,
    /// It begins with the letter n, and no number near it makes it a fit.
    pub lone: bool,
}

impl Run {
    pub fn local(&self, [x, y]: Point) -> Point {
        let [cos, sin] = self.along;
        [x * cos + y * sin, x * sin - y * cos]
    }

    pub fn corner(&self, u: f64, v: f64) -> Point {
        let [cos, sin] = self.along;
        [u * cos + v * sin, u * sin - v * cos]
    }

    pub fn corners(&self, more: f64) -> [Point; 4] {
        let (x0, x1) = (self.x0 - more, self.x1 + more);
        let (low, high) = (self.low - more, self.high + more);
        [
            self.corner(x0, low),
            self.corner(x1, low),
            self.corner(x1, high),
            self.corner(x0, high),
        ]
    }

    pub fn middle(&self) -> Point {
        self.corner((self.x0 + self.x1) / 2.0, (self.low + self.high) / 2.0)
    }

    /// The box on the page of a box in the axes of this run: from u0 to u1 and from v0 to v1.
    pub fn area(&self, u0: f64, u1: f64, v0: f64, v1: f64) -> Area {
        box_of(&[
            self.corner(u0, v0),
            self.corner(u1, v0),
            self.corner(u1, v1),
            self.corner(u0, v1),
        ])
    }

    pub fn same_way(&self, o: &Self) -> bool {
        self.along[0] * o.along[0] + self.along[1] * o.along[1] > 0.999
    }

    /// The straight lines in a box of this run's axes, in these axes too, with their numbers.
    pub fn lines(&self, ground: &Ground, area: Area) -> Vec<(usize, [Point; 2])> {
        let all = ground.lines_in(area).into_iter();
        all.map(|(i, l)| (i, l.map(|p| self.local(p)))).collect()
    }

    pub fn has_digit(&self) -> bool {
        self.text.chars().any(|c| c.is_ascii_digit())
    }

    /// `away`: how much farther before the number the sign stands than usual, in heights of the letters.
    fn put(&mut self, before: char, away: f64) {
        self.text.insert(0, before);
        self.x0 -= (1.2 + away) * self.size;
    }
}

/// The part of two runs that lies over each other along the letters.
pub fn over(a: &Run, b: &Run) -> f64 {
    a.x1.min(b.x1) - a.x0.max(b.x0)
}

fn run(ground: &Ground, i: usize) -> Run {
    let t = &ground.texts[i];
    let mut out = Run {
        text: t.text.trim().to_string(),
        along: t.along,
        size: t.height,
        x0: 0.0,
        x1: 0.0,
        y: 0.0,
        low: 0.0,
        high: 0.0,
        from: vec![i],
        odd: false,
        frame: None,
        bracket: None,
        limits: None,
        row: None,
        stacked: false,
        crossed: false,
        pair: None,
        after: None,
        vague: Vec::new(),
        pieces: Vec::new(),
        whole: None,
        nil: false,
        lone: false,
    };
    let [x0, y] = out.local(t.at);
    (out.x0, out.x1, out.y) = (x0, x0 + t.width, y);
    let pieces = t.parts.iter().map(|p| Piece {
        text: p.text.trim().to_string(),
        x0: x0 + p.from,
        x1: x0 + p.to,
        size: p.height,
        from: vec![i],
    });
    out.pieces = pieces.collect();
    (out.low, out.high) = (y - 0.1 * t.height, y + 0.8 * t.height);
    out
}

/// Where upright lines stand between two places, as in a tolerance frame or a table.
fn posts(ground: &Ground, r: &Run, u0: f64, u1: f64) -> Vec<f64> {
    let v = r.y + 0.35 * r.size;
    let lines = r.lines(ground, r.area(u0, u1, v, v)).into_iter();
    lines
        .filter(|(_, [a, b])| {
            (a[0] - b[0]).abs() < 0.05 * r.size
                && (a[1] - b[1]).abs() > 1.1 * r.size
                && a[0] >= u0 - 0.1
                && a[0] <= u1 + 0.1
                && a[1].min(b[1]) < v
                && a[1].max(b[1]) > v
        })
        .map(|(_, l)| l[0][0])
        .collect()
}

/// Two cells of a frame can come as one text, "0.02 A": it is cut where the upright lines stand.
fn cells(ground: &Ground, r: Run) -> Vec<Run> {
    let words: Vec<String> = r.text.split_whitespace().map(String::from).collect();
    if words.len() < 2 {
        return vec![r];
    }
    let mut at = posts(ground, &r, r.x0, r.x1);
    at.retain(|x| *x > r.x0 && *x < r.x1);
    at.sort_by(f64::total_cmp);
    at.dedup_by(|b, a| *b - *a <= 0.5);
    if at.len() != words.len() - 1 {
        return vec![r];
    }
    let e = 0.2 * r.size;
    let last = words.len() - 1;
    let each = words.into_iter().enumerate();
    each.map(|(i, text)| Run {
        text,
        x0: if i > 0 { at[i - 1] + e } else { r.x0 },
        x1: if i < last { at[i] - e } else { r.x1 },
        pieces: Vec::new(),
        ..r.clone()
    })
    .collect()
}

/// The pieces on one line in one direction become one run.
fn join(row: Vec<Run>, ground: &Ground) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    for r in row {
        let Some(last) = out.last_mut() else {
            out.push(r);
            continue;
        };
        let gap = r.x0 - last.x1;
        let em = r.size.max(last.size);
        let apart = (r.y - last.y).abs() > 0.12 * em
            || r.size.min(last.size) < 0.7 * em
            || !(-0.4 * em..=2.2 * em).contains(&gap)
            || stays_apart(last, &r)
            || !posts(ground, last, last.x1, r.x0).is_empty();
        if apart {
            out.push(r);
            continue;
        }
        let sign = if gap > 0.15 * em {
            sign_in(ground, last, last.x1 - 0.12 * em, r.x0 + 0.12 * em)
        } else {
            Sign::None
        };
        // It belongs to the number behind it, also a little away from it (#126).
        if sign == Sign::None && gap >= 0.6 * em && !sign_before(&last.text, &r.text) {
            out.push(r);
            continue;
        }
        if last.pieces.is_empty() {
            last.pieces.push(Piece::of(last));
        }
        if r.pieces.is_empty() {
            last.pieces.push(Piece::of(&r));
        }
        last.pieces.extend(r.pieces.iter().cloned());
        match sign {
            Sign::None if gap > 0.13 * last.size => last.text.push(' '),
            Sign::None => {}
            Sign::Known('°') => last.text.push('°'),
            Sign::Known(c) => last.text.extend([' ', c]),
            Sign::Odd => last.text.push_str(" ?"),
        }
        last.text.push_str(&r.text);
        last.x1 = r.x1;
        last.crossed |= r.crossed;
        last.from.extend(r.from);
    }
    out
}

/// Where a run stands, for the others on its line.
struct Span {
    along: Point,
    y: f64,
    x0: f64,
    x1: f64,
}

/// A sign that is drawn before the first letter. One that is not known is no reason to be sure (`odd`).
fn first(ground: &Ground, r: &mut Run, spans: &[Span]) {
    let sign = |r: &Run, away: f64, x0: f64| {
        // What stands in the cell before this one is no sign of this number (#111).
        let from = x0 - (1.7 + away) * r.size;
        let start = posts(ground, r, from, x0).into_iter().fold(from, f64::max);
        sign_in(ground, r, start, x0 + 0.1 * r.size)
    };
    let number = r.text.starts_with('(') || is_number(&r.text);
    let before = if number {
        sign(r, 0.0, r.x0)
    } else {
        Sign::None
    };
    // A Ø can also stand a little away (#126), but not with another text between: then it is the sign of that one.
    let alone = |away: f64| {
        !spans.iter().any(|o| {
            o.along[0] * r.along[0] + o.along[1] * r.along[1] > 0.999
                && (o.y - r.y).abs() < r.size
                && o.x1 > r.x0 - (1.7 + away) * r.size
                && o.x0 < r.x0
        })
    };
    let is_far = |away: &f64| alone(*away) && sign(r, *away, r.x0) == Sign::Known('Ø');
    let far = match before {
        Sign::Known('Ø') => Some(0.0),
        Sign::None | Sign::Odd if number => AWAY.into_iter().find(is_far),
        _ => None,
    };
    // Where that Ø begins, to a tenth of a letter: what stands before it is looked for from there on.
    let edge = far.map(|away| {
        let at = |k: u32| r.x0 - (1.7 + away - 0.1 * f64::from(k)) * r.size;
        let whole = |k: &u32| sign_in(ground, r, at(*k), r.x0 + 0.1 * r.size) == Sign::Known('Ø');
        at((1..=17).take_while(whole).last().unwrap_or(0)) - 0.1 * r.size
    });
    r.odd = far.is_none() && before == Sign::Odd;
    match (far, before) {
        (Some(away), _) => r.put('Ø', away),
        (_, Sign::Known(c)) if matches!(c, '□' | '↧' | '⌵' | '⌴' | '±') => r.put(c, 0.0),
        // It is known, but it is no sign that a size has.
        (_, Sign::Known(_)) => r.odd = true,
        _ => {}
    }
    // Before a Ø there can be one more: a counterbore, a countersink.
    if r.text.starts_with('Ø')
        && let Sign::Known(c @ ('⌵' | '⌴')) = sign(r, 0.0, edge.unwrap_or(r.x0))
    {
        r.put(c, 0.0);
    }
}

fn degree(ground: &Ground, r: &mut Run) {
    let is_degree = |u0, u1| sign_in(ground, r, u0, u1) == Sign::Known('°');
    if r.text.ends_with(|c: char| c.is_ascii_digit()) {
        if is_degree(r.x1 - 0.15 * r.size, r.x1 + 0.5 * r.size) {
            r.text.push('°');
            r.x1 += 0.35 * r.size;
        }
    } else if r.text.starts_with('(')
        && r.text.ends_with(" )")
        && is_degree(r.x1 - 0.95 * r.size, r.x1 - 0.2 * r.size)
    {
        r.text.truncate(r.text.len() - 2);
        r.text.push_str("°)");
    }
}

/// All runs of the page with their signs, frames and brackets.
pub fn runs_of(ground: &mut Ground) -> Vec<Run> {
    let mut ways: Vec<(i64, Vec<Run>)> = Vec::new();
    for (i, t) in ground.texts.iter().enumerate() {
        let way = t.along[1].atan2(t.along[0]).to_degrees().round() as i64;
        let own = cells(ground, run(ground, i));
        match ways.iter_mut().find(|(w, _)| *w == way) {
            Some((_, list)) => list.extend(own),
            None => ways.push((way, own)),
        }
    }
    ground.aside = set_aside(ways.iter().flat_map(|(_, list)| list), ground);
    let mut all = Vec::new();
    for (_, way) in ways {
        let mut group = slanted(way, ground);
        // Lines of text from top to bottom, each from its first letter on.
        group.sort_by(|a, b| b.y.total_cmp(&a.y));
        let mut rows: Vec<Vec<Run>> = Vec::new();
        for r in group {
            match rows.last_mut() {
                Some(row) if row[0].y - r.y <= 0.12 * r.size => row.push(r),
                _ => rows.push(vec![r]),
            }
        }
        for mut row in rows {
            row.sort_by(|a, b| a.x0.total_cmp(&b.x0));
            all.extend(join(row, ground));
        }
    }
    let span = |r: &Run| Span {
        along: r.along,
        y: r.y,
        x0: r.x0,
        x1: r.x1,
    };
    let spans: Vec<Span> = all.iter().map(span).collect();
    for r in &mut all {
        first(ground, r, &spans);
        degree(ground, r);
    }
    let mut out = stack(cut(all, ground), ground);
    zeros(&mut out);
    lone_letters(&mut out);
    for r in &mut out {
        // One sign before two limits stands at the middle of both.
        if r.pair.is_some() && !r.text.starts_with('Ø') {
            first(ground, r, &spans);
        }
        r.frame = frame(ground, r);
        r.bracket = ring(r, ground);
    }
    out
}
