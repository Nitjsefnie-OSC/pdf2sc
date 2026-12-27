//! What a note about a thread says of its hole: `4X #4-40 UNC-2B THRU`. The drilled size is seldom on the drawing; then it
//! is the usual tap drill, as an assumption that the person sees and can change (#62).
//! Provenance: original code; the numbers are those of thread_table.rs.

use super::thread_table::{INCH, METRIC, between, core, outside};
use crate::file::Unit;
use crate::measure::tidy;
use crate::number::decimal_of;

/// A tapped hole.
#[derive(Clone, Debug, PartialEq)]
pub struct Tap {
    /// `#4-40`, `1/4-20`, `M6x1`
    pub name: String,
    /// The drilled size as text, its number and its unit.
    pub text: String,
    pub drill: f64,
    pub unit: Unit,
    /// The least and the greatest diameter of the thread in mm: its core and its outside.
    pub core: f64,
    pub major: f64,
    /// The drawing does not say the drilled size.
    pub assumed: bool,
    pub typical: bool,
}

/// What a note about a thread is for the builder.
#[derive(Clone, Debug, PartialEq)]
pub enum Thread {
    Hole(Tap),
    /// A thread outside, as on a screw: it has no hole.
    Outside,
    /// The rule that stops the builder when it needs this hole, and the word that it is about.
    Open(&'static str, String),
}

pub const NOT_LISTED: &str = "a thread that is not in the table of tap drills";
pub const NO_DEPTH: &str = "a thread that is not said to go through";
pub const RANGE: &str = "a drill that is not between the core and the outside of its thread";
pub const COUNTS: &str = "a thread with more than one number of holes";
pub const WORD: &str = "a word at a thread that the builder does not know";

/// `4X `, `4 HOLES ` before the thread: how many is said by the count of the note already.
fn without_count(text: &str) -> &str {
    let rest = text.trim_start_matches(|c: char| c.is_ascii_digit());
    let count = text.len() - rest.len();
    let word = rest.trim_start();
    let mut marks = ["X", "x", "×"].iter().filter_map(|x| word.strip_prefix(x));
    if (1..=3).contains(&count) {
        if let Some(rest) = marks.next() {
            return rest.trim_start();
        }
        let (first, more) = word.split_once(' ').unwrap_or((word, ""));
        if is_places(first) {
            return more.trim_start();
        }
    }
    text
}

fn is_places(word: &str) -> bool {
    let word = word.trim_end_matches('.').to_uppercase();
    matches!(
        word.as_str(),
        "HOLE" | "HOLES" | "PLACE" | "PLACES" | "PL" | "PLC" | "PLCS"
    )
}

fn is_count(word: &str) -> bool {
    (1..=3).contains(&word.len()) && word.chars().all(|c| c.is_ascii_digit())
}

/// How many holes the text itself says: `4X`, `4 HOLES`, `2 PLACES`. More than one number when it is not clear.
pub fn counts(note: &str) -> Vec<u32> {
    let text = note.to_uppercase().replace(['(', ')', ',', ';'], " ");
    let text = text.replace('×', "X");
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut out: Vec<u32> = Vec::new();
    for (i, word) in words.iter().enumerate() {
        let next = words.get(i + 1);
        // `4 X M6`, but not the pitch in `M8 X 1 X 20`.
        let first = i == 0 && next == Some(&"X");
        let said = match word.strip_suffix('X') {
            Some(n) => n,
            None if first || next.is_some_and(|w| is_places(w)) => word,
            None => continue,
        };
        let n = said.parse().ok().filter(|_| is_count(said));
        out.extend(n.filter(|n| !out.contains(n)));
    }
    out
}

/// The digits, points and slashes at the start, and the rest.
fn number(text: &str) -> (&str, &str) {
    let own = |c: char| !(c.is_ascii_digit() || "./".contains(c));
    text.split_at(text.find(own).unwrap_or(text.len()))
}

/// The thread itself at the start of a text.
struct Named {
    name: String,
    /// In mm: its outside and, when the pitch is known, its core.
    major: f64,
    core: Option<f64>,
    /// The drill of the table.
    listed: Option<(&'static str, Unit)>,
}

/// The thread, and what is left of the text behind it.
fn named(text: &str) -> Option<(Named, &str)> {
    if let Some(rest) = text.strip_prefix(['M', 'm']) {
        let (size, rest) = number(rest);
        let wide: f64 = size.parse().ok()?;
        let after = rest.trim_start();
        let (pitch, rest) = match after.strip_prefix(['X', 'x', '×']) {
            Some(more) => {
                let (pitch, rest) = number(more.trim_start());
                (Some(pitch.parse::<f64>().ok()?), rest)
            }
            None => (None, rest),
        };
        let row = METRIC
            .iter()
            .find(|(d, p, coarse, _)| *d == wide && pitch.map_or(*coarse, |own| own == *p));
        let pitch = row.map(|r| r.1).or(pitch);
        let name = pitch.map_or(format!("M{wide}"), |p| format!("M{wide}x{p}"));
        let thread = Named {
            name,
            major: wide,
            core: pitch.map(|p| core(wide, p)),
            listed: row.map(|r| (r.3, Unit::Mm)),
        };
        return Some((thread, rest));
    }
    let bare = text.strip_prefix('#').unwrap_or(text);
    let (size, rest) = number(bare);
    let (threads, rest) = number(rest.trim_start().strip_prefix('-')?.trim_start());
    if size.is_empty() || threads.is_empty() {
        return None;
    }
    let row = INCH.iter().find(|(s, t, ..)| *s == size && *t == threads);
    let sign = if size.contains(['/', '.']) { "" } else { "#" };
    let major = row.map(|r| r.2).or_else(|| outside(size))?;
    let many = threads.parse::<f64>().ok().filter(|n| *n > 0.0);
    let thread = Named {
        name: format!("{sign}{size}-{threads}"),
        major: major * Unit::Inch.factor(),
        core: many.map(|n| core(major, 1.0 / n) * Unit::Inch.factor()),
        listed: row.map(|r| (r.3, Unit::Inch)),
    };
    Some((thread, rest))
}

/// `2B`, `6H`: Some(true) for a thread inside, Some(false) for one outside, None for no class at all.
fn class(word: &str) -> Option<bool> {
    let mut letters = word
        .trim_start_matches(|c: char| c.is_ascii_digit())
        .chars();
    let digits = word.len() - letters.as_str().len();
    match (digits, letters.next(), letters.next()) {
        (1, Some('B' | 'G' | 'H'), None) => Some(true),
        (1, Some('A' | 'g' | 'h'), None) => Some(false),
        _ => None,
    }
}

/// Reads the note. `unit`: that of the drawing, for a drilled size that stands in the note.
pub fn thread(note: &str, unit: Unit) -> Thread {
    let text = note.replace(['(', ')', ',', ';', '\u{2010}', '\u{2011}'], " ");
    let text = text
        .replace(['\u{2012}', '\u{2013}'], "-")
        .replace('↧', " DEEP ");
    let text = text.replace('Ø', " Ø").replace("Ø ", "Ø");
    let mut rest = without_count(text.trim());
    let mut through = false;
    // TAP 1/4-20, DRILL AND TAP M6, TAPPED THRU 8-32.
    while let Some((word, more)) = rest.split_once(' ') {
        match word.to_uppercase().as_str() {
            "THRU" => through = true,
            "TAP" | "TAPPED" | "THREAD" | "THREADED" | "DRILL" | "DRILLED" | "AND" | "&" => {}
            _ => break,
        }
        rest = more.trim_start();
    }
    let short = |word: &str| crate::short(word, 40);
    let Some((its, rest)) = named(rest) else {
        return Thread::Open(NOT_LISTED, short(note));
    };
    let (mut typical, mut deep, mut drilled) = (false, false, false);
    let (mut own, mut other): (Vec<&str>, Vec<&str>) = (Vec::new(), Vec::new());
    let mut words = rest.split([' ', '-']).filter(|w| !w.is_empty()).peekable();
    while let Some(word) = words.next() {
        if let Some(inside) = class(word) {
            if !inside {
                return Thread::Outside;
            }
            continue;
        }
        let upper = word.trim_end_matches('.').to_uppercase();
        let count = upper.strip_suffix('X').unwrap_or(&upper);
        let whole = !count.is_empty() && count.chars().all(|c| c.is_ascii_digit());
        if whole && (count != upper || words.peek().is_some_and(|w| is_places(w))) {
            continue; // 4X, 4 PLACES
        }
        match upper.as_str() {
            "THRU" | "THROUGH" => through = true,
            "ALL" if through => {}
            "UNC" | "UNF" | "UNEF" | "UN" | "NC" | "NF" | "TAP" | "TAPPED" | "THREAD"
            | "THREADS" | "THREADED" | "RH" | "LH" => {}
            "TYP" => typical = true,
            "DEEP" | "DP" | "DEPTH" => deep = true,
            "DRILL" | "DRILLED" => drilled = true,
            _ if is_places(word) => {}
            _ => match decimal_of(word.trim_start_matches('Ø')) {
                Some(_) => {
                    drilled |= word.starts_with('Ø');
                    own.push(word.trim_start_matches('Ø'));
                }
                None => other.push(word),
            },
        }
    }
    let about = |word: String| format!("\"{}\"", short(&word));
    if deep || !through {
        return Thread::Open(NO_DEPTH, about(note.into()));
    }
    if !other.is_empty() || own.len() > 1 || drilled != (own.len() == 1) {
        other.extend(own);
        let word = if other.is_empty() {
            note.into()
        } else {
            other.join(" ")
        };
        return Thread::Open(WORD, about(word));
    }
    let (name, major) = (its.name, its.major);
    // A pitch that leaves less than half of the thread is none: 1-8 is one inch and not #1.
    let core = its.core.filter(|c| *c > 0.5 * major);
    let from = own.first().map(|o| (*o, unit)).or(its.listed);
    let (Some(core), Some((text, unit))) = (core, from) else {
        return Thread::Open(NOT_LISTED, about(name));
    };
    let Some(drill) = decimal_of(text).filter(|d| *d >= crate::number::LEAST) else {
        return Thread::Open(WORD, about(text.into()));
    };
    if !between(core, major, drill * unit.factor()) {
        let part = |mm: f64| tidy(mm / unit.factor(), 4);
        let (low, high, sign) = (part(core), part(major), unit.sign());
        let about = format!("\"{text}\", and {name} goes from {low} to {high} {sign}");
        return Thread::Open(RANGE, about);
    }
    Thread::Hole(Tap {
        name,
        text: text.into(),
        drill,
        unit,
        core,
        major,
        assumed: own.is_empty(),
        typical,
    })
}

impl Tap {
    /// The drilled diameter in mm.
    pub fn value(&self) -> f64 {
        self.drill * self.unit.factor()
    }

    /// `thread_4_40_drill`
    pub fn role(&self) -> String {
        let plain = |c: char| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        };
        let name: String = self.name.chars().map(plain).collect();
        format!("thread_{}_drill", name.trim_start_matches('_'))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hole(note: &str) -> Tap {
        match thread(note, Unit::Inch) {
            Thread::Hole(tap) => tap,
            other => panic!("{note}: {other:?}"),
        }
    }

    #[test]
    fn a_thread_without_a_drill_gets_the_one_of_the_table() {
        for (note, name, drill, unit) in [
            ("4X #4-40 UNC-2B THRU", "#4-40", ".0890", Unit::Inch),
            ("4 HOLES 4-40 THRU ALL", "#4-40", ".0890", Unit::Inch),
            ("1/4-20 UNC - 2B THRU 4X", "1/4-20", ".2010", Unit::Inch),
            ("TAPPED THRU 8-32", "#8-32", ".1360", Unit::Inch),
            ("DRILL AND TAP 10-32 THRU", "#10-32", ".1590", Unit::Inch),
            ("2x M6 THRU", "M6x1", "5.00", Unit::Mm),
            ("M8 X 1.0 - 6H THRU", "M8x1", "7.00", Unit::Mm),
            ("M10x1.5-6H THRU TYP", "M10x1.5", "8.50", Unit::Mm),
        ] {
            let tap = hole(note);
            assert_eq!(
                (tap.name.as_str(), tap.text.as_str()),
                (name, drill),
                "{note}"
            );
            assert!(tap.assumed && tap.unit == unit, "{note}");
        }
        assert_eq!(hole("4X #4-40 UNC-2B THRU").role(), "thread_4_40_drill");
        assert_eq!(hole("1/4-20 THRU").role(), "thread_1_4_20_drill");
        assert!(hole("M10x1.5 THRU TYP").typical);
    }

    #[test]
    fn a_drill_that_stands_in_the_note_wins() {
        for note in ["#4-40 UNC-2B THRU, .0935 DRILL", "#4-40 Ø.0935 THRU"] {
            let tap = hole(note);
            assert_eq!((tap.text.as_str(), tap.assumed), (".0935", false), "{note}");
        }
    }

    #[test]
    fn a_thread_that_is_not_in_the_table_takes_the_drill_of_its_note() {
        // The two charts differ about this one (docs/decisions/62-tap-drill.md): a person has to say it.
        let tap = hole("#10-24 UNC THRU, .15 DRILL");
        assert_eq!((tap.name.as_str(), tap.assumed), ("#10-24", false));
        assert!((tap.major / Unit::Inch.factor() - 0.190).abs() < 1e-9);
    }

    #[test]
    fn a_note_says_how_many_holes_it_is_for() {
        for (note, n) in [
            ("4X #4-40 UNC-2B THRU", vec![4]),
            ("4 X M6 THRU", vec![4]),
            ("4× M6 THRU", vec![4]),
            ("4 × M6 THRU", vec![4]),
            ("4 HOLES 4-40 THRU", vec![4]),
            ("1/4-20 THRU (4 PLACES)", vec![4]),
            ("4X M6 THRU, 4 PLCS", vec![4]),
            ("4X M6 THRU, 2 PLACES", vec![4, 2]),
            ("M8 X 1 THRU", vec![]),
            ("M8 × 1 × 20", vec![]),
            ("M6x1 THRU", vec![]),
        ] {
            assert_eq!(counts(note), n, "{note}");
        }
    }

    #[test]
    fn what_is_not_clear_is_a_question_and_a_screw_has_no_hole() {
        for (note, rule) in [
            ("#10-24 UNC THRU", NOT_LISTED),
            ("7/8-9 UNC THRU", NOT_LISTED),
            ("M8x0.75 THRU", NOT_LISTED),
            ("M20 THRU", NOT_LISTED),
            ("1/4 NPT THRU", NOT_LISTED),
            ("#4-40 UNC-2B", NO_DEPTH),
            ("#4-40 UNC-2B .50 DEEP", NO_DEPTH),
            ("M6 ↧ 12", NO_DEPTH),
            ("#4-40 THRU, .0089 DRILL", RANGE),
            ("#4-40 THRU, .112 DRILL", RANGE),
            ("M20 THRU, .7 DRILL", NOT_LISTED),
            ("1-8 UNC THRU, .07 DRILL", NOT_LISTED),
            ("#4-40 HELICOIL THRU", WORD),
            ("#4-40 .25 THRU", WORD),
            ("#4-40 THRU #43 DRILL", WORD),
        ] {
            let got = thread(note, Unit::Inch);
            assert!(
                matches!(&got, Thread::Open(r, _) if *r == rule),
                "{note}: {got:?}"
            );
        }
        for note in ["M20 x 1.5 - 6g", "1/4-20 UNC-2A"] {
            assert_eq!(thread(note, Unit::Mm), Thread::Outside, "{note}");
        }
    }
}
