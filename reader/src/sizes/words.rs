//! What a text of a drawing says: a plain length, diameter or radius, or something that is not read yet.
//! Provenance: port of `web/page/read-words.js`, of this repository, for plain sizes. Of a tolerance, a count, a thread, a depth
//! and other words only that they are there is known (#167).

use super::brackets::Bracket;
use super::doubt::{Doubt, Later};
use super::letters::{strange, tidy, upper};
use super::run::Run;
use super::scan::{COUNTED, Scan};
use super::twice::{brackets, rounded, second};
use super::{Unit, value::value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    Length,
    Diameter,
    Radius,
    /// No plain size: an angle, a thread, a depth or a chamfer by itself.
    Other(Later),
}

/// What was read in one text.
#[derive(Clone, Debug)]
pub struct Reading {
    pub sort: Sort,
    pub text: String,
    pub value: Option<f64>,
    pub count: u32,
    /// The unit that stands at the number itself, or that two numbers for one size say.
    pub unit: Option<Unit>,
    pub reference: bool,
    /// A sign says that it is a size.
    pub signed: bool,
    /// A number among other words: it counts only when it stands at a line.
    pub loose: bool,
    pub doubts: Vec<Doubt>,
}

impl Reading {
    pub fn is_size(&self) -> bool {
        !matches!(self.sort, Sort::Other(_))
    }

    pub fn is_round(&self) -> bool {
        matches!(self.sort, Sort::Diameter | Sort::Radius)
    }

    pub fn doubt(&mut self, doubt: Doubt) {
        if !self.doubts.contains(&doubt) {
            self.doubts.push(doubt);
        }
    }

    pub fn has(&self, later: Later) -> bool {
        self.doubts.contains(&Doubt::NotYet(later))
    }

    fn nothing(text: &str, loose: bool, doubt: Doubt) -> Self {
        Self {
            sort: Sort::Length,
            text: text.into(),
            value: None,
            count: 1,
            unit: None,
            reference: false,
            signed: false,
            loose,
            doubts: vec![doubt],
        }
    }

    fn other(later: Later, text: &str) -> Self {
        Self {
            sort: Sort::Other(later),
            count: super::other::times_in(text),
            doubts: Vec::new(),
            loose: false,
            ..Self::nothing(text, false, Doubt::Strange)
        }
    }
}

/// A tolerance, a count or a word such as TYP that stands alone: it says something about the size beside it.
pub fn is_mark(text: &str) -> bool {
    let up = upper(&tidy(text));
    let inner = up.strip_prefix('(').unwrap_or(&up);
    let inner = inner.strip_suffix(')').unwrap_or(inner);
    let mut s = Scan::new(inner);
    if s.tolerance(true) || (s.any("+").is_some() && s.digits().is_some()) {
        let _ = s.degree() || s.unit().is_some();
        return s.at_end();
    }
    let mut s = Scan::new(&up);
    if s.times_behind().is_some() && s.at_end() {
        return true;
    }
    // R10 alone is a radius and M6 a thread, no fit.
    let digits = inner.trim_start_matches(['S', 'R', ' ', 'M']);
    let known =
        inner.starts_with(['R', 'S', 'M']) && digits.starts_with(|c: char| c.is_ascii_digit());
    let mut s = Scan::new(inner);
    while s.behind().is_some() {}
    !known && !inner.is_empty() && s.rest().trim_matches([' ', ',']).is_empty()
}

struct Parts {
    sign: String,
    number: String,
    count: Option<(u32, bool)>,
    unit: Option<bool>,
    degree: bool,
}

/// The front part that each size has: its count, its sign, its number and its unit.
fn front(s: &mut Scan) -> Option<Parts> {
    let count = s.times_before();
    let from = s.at;
    if s.any("Ø□").is_none() && !s.word("SØ") && !s.word("SR") && !s.word("R") && s.word("DIA")
    {
        let _ = s.any(".");
    }
    let sign = s.since(from);
    s.space();
    let number = s.number()?;
    Some(Parts {
        sign,
        number,
        count,
        degree: s.degree(),
        unit: s.unit(),
    })
}

/// A whole text that is one size, or nothing. `unit`: that of the drawing.
pub fn size(text: &str, unit: Option<Unit>) -> Option<Reading> {
    let bare = text.strip_prefix('(').and_then(|t| t.strip_suffix(')'));
    let up = upper(bare.unwrap_or(text));
    let mut s = Scan::new(&up);
    let Parts {
        sign,
        number,
        count,
        degree,
        unit: own,
    } = front(&mut s)?;
    if degree {
        return Some(Reading::other(Later::Angle, text));
    }
    let mut later = Vec::new();
    s.space();
    if s.tolerance(true) {
        later.push(Later::Tolerance);
    }
    let own = own.or_else(|| s.unit());
    if s.degree() {
        return Some(Reading::other(Later::Angle, text));
    }
    let bevel = s.maybe(|s| {
        s.space();
        s.any("X×")?;
        s.space();
        s.number()?;
        s.degree().then_some(())
    });
    if bevel.is_some() {
        later.push(Later::Chamfer);
    }
    let mut words = Vec::new();
    while let Some(word) = s.behind() {
        words.push(word.trim_end_matches('.').to_string());
    }
    let times = s.times_behind();
    if !s.at_end() {
        return None;
    }
    // 1.01-1.03 is a range or two limits, and no size with its tolerance.
    let has = |list: &[&str]| words.iter().any(|w| list.contains(&w.as_str()));
    let round = sign.contains('Ø') || sign.starts_with("DIA") || has(&["DIA"]);
    let radius = sign.ends_with('R') || has(&["R", "RAD"]);
    let sort = match (round, radius) {
        (true, _) => Sort::Diameter,
        (_, true) => Sort::Radius,
        _ => Sort::Length,
    };
    if count.is_some() || times.is_some() || words.iter().any(|w| COUNTED.contains(&w.as_str())) {
        later.push(Later::Count);
    }
    let known = ["DIA", "R", "RAD", "REF", "THRU", "THRU ALL"];
    let others = words
        .iter()
        .any(|w| !known.contains(&w.as_str()) && !COUNTED.contains(&w.as_str()));
    if others || (round && radius) || sign.contains(['S', '□']) {
        later.push(Later::Words);
    }
    let own = own.map(|mm| if mm { Unit::Mm } else { Unit::Inch });
    let mut doubts: Vec<Doubt> = later.into_iter().map(Doubt::NotYet).collect();
    let read = match (own, unit) {
        (Some(own), Some(unit)) if own != unit => {
            doubts.push(Doubt::OtherUnit(own));
            None
        }
        _ => value(&number)
            .map_err(|why| doubts.push(Doubt::NoValue(why)))
            .ok(),
    };
    let before = match sort {
        Sort::Diameter => "Ø",
        Sort::Radius => "R",
        _ => "",
    };
    let count = count.map(|(n, _)| n).or(times).unwrap_or(1);
    Some(Reading {
        sort,
        text: format!("{before}{number}"),
        value: read,
        count: count.max(1),
        unit: own,
        reference: bare.is_some() || has(&["REF"]),
        signed: !sign.is_empty() || sort != Sort::Length,
        loose: false,
        doubts,
    })
}

/// A size among other words: DRILL .213, .256 TO PIN, .7500 (.745).
fn among(text: &str, unit: Option<Unit>) -> Option<Reading> {
    let chars: Vec<char> = upper(text).chars().collect();
    let is_word = |c: &char| c.is_ascii_uppercase() || matches!(c, ' ' | '.');
    let most = chars.iter().take(26).take_while(|c| is_word(c)).count();
    let starts = (3..=most).rev().filter(|i| chars[i - 1] == ' ').chain([0]);
    for start in starts {
        if start > 0 && !chars[0].is_ascii_uppercase() {
            continue;
        }
        let rest: String = chars[start..].iter().collect();
        let mut s = Scan::new(&rest);
        if front(&mut s).is_none() {
            continue;
        }
        let _ = s.maybe(|s| {
            s.space();
            s.tolerance(false).then_some(())
        });
        let end = start + s.at;
        let words = &chars[end..];
        let goes_on = words.first().is_some_and(|c| " ,;(+/±*-".contains(*c));
        if !(words.is_empty() || (goes_on && words.len() <= 51)) || words.len() + start == 0 {
            continue;
        }
        let own: String = text.chars().skip(start).take(end - start).collect();
        if let Some(mut read) = size(&own, unit).filter(Reading::is_size) {
            read.loose = true;
            read.doubt(Doubt::NotYet(Later::Words));
            // 2 DRILL 3/8: the first number is a count, or nobody knows.
            let whole = own.chars().all(|c| c.is_ascii_digit());
            let after: String = words.iter().collect();
            let made = ["DRILL", "BORE", "REAM"].iter().any(|w| after.contains(w));
            if whole && made && after.contains(|c: char| c.is_ascii_digit()) {
                read.value = None;
            }
            return Some(read);
        }
    }
    None
}

/// The size of a hole with what follows it: Ø9 ↧12.
fn with_depth(text: &str, unit: Option<Unit>) -> Option<Reading> {
    let at = super::other::depth_at(&upper(text))?;
    let before: String = text.chars().take(at).collect();
    let before = before
        .trim_end()
        .trim_end_matches(['X', 'x', '×'])
        .trim_end();
    if before.is_empty() {
        return Some(Reading::other(Later::Depth, text));
    }
    let mut read = size(before, unit)?;
    read.doubt(Doubt::NotYet(Later::Depth));
    Some(read)
}

fn parts(text: &str, unit: Option<Unit>) -> Option<Reading> {
    let up = upper(text);
    if super::other::is_thread(&up) {
        return Some(Reading::other(Later::Thread, text));
    }
    if super::other::is_chamfer(&up) {
        return Some(Reading::other(Later::Chamfer, text));
    }
    // The counterbore or countersink of a hole: the size itself is plain.
    if let Some(rest) = text.strip_prefix(['⌴', '⌵']) {
        return parts(rest.trim_start(), unit);
    }
    let unread = || {
        let short = text.chars().count() <= 40;
        short.then(|| Reading::nothing(text, true, Doubt::NotYet(Later::Words)))
    };
    let mut s = Scan::new(up.trim_start_matches('('));
    if s.short().is_some() {
        s.space();
        if s.any_word(&COUNTED).is_some() && !s.rest().contains(|c: char| c.is_ascii_digit()) {
            return unread();
        }
    }
    with_depth(text, unit)
        .or_else(|| size(text, unit))
        .or_else(|| among(text, unit))
        .or_else(unread)
}

/// What a run says; `None` when it is no size and nothing like one.
pub fn read_run(r: &Run, unit: Option<Unit>) -> Option<Reading> {
    let both = tidy(&r.text);
    if r.nil || (r.limits.is_none() && is_mark(&both)) {
        return None;
    }
    let (mut text, inside) = brackets(&both);
    let square = inside.is_empty() && both.starts_with('[') && both.ends_with(']');
    if square {
        text = both.trim_matches(['[', ']', ' ']).to_string();
    }
    if !text.contains(|c: char| c.is_ascii_digit()) || text.chars().count() > 80 {
        return None;
    }
    if strange(&text) {
        let short = (2..=20).contains(&text.chars().count());
        let letters = text.contains(|c: char| c.is_ascii_alphabetic());
        return (short && !letters).then(|| Reading::nothing(&text, false, Doubt::Strange));
    }
    let mut read = rounded(&text, unit).or_else(|| parts(&text, unit))?;
    if !read.is_size() {
        return Some(read);
    }
    match &inside[..] {
        [] => {}
        [one] => second(&mut read, one, unit),
        more => read.doubt(Doubt::NotTheSame(more.join(" "))),
    }
    if square {
        read.doubt(Doubt::SquareBrackets);
    }
    if r.limits.is_some() {
        read.doubt(Doubt::NotYet(Later::Tolerance));
    }
    match r.bracket {
        Some(Bracket::Both) => read.reference = true,
        Some(_) => read.doubt(Doubt::Bracket),
        None => {}
    }
    if let Some(other) = &r.twin {
        read.doubt(Doubt::MaybeLimits(other.clone()));
    }
    Some(read)
}
