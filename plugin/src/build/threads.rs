//! What a note about a thread says of its hole: `4X #4-40 UNC-2B THRU`. The drilled size is seldom on the drawing; then it
//! is the usual tap drill, as an assumption that the person sees and can change (#62).
//! Provenance: original code. The tap drills are those for 75 % of the thread in two public charts, read 2026-12-27:
//! "Drill and Tap Chart", University of Pennsylvania, https://medesign.seas.upenn.edu/index.php/Guides.TapDrillChart
//! and "Tap & Drill Chart", LittleMachineShop.com, pages 1 and 2,
//! https://web.mae.ufl.edu/designlab/Lab%20Assignments/EML2322L%20Tap%20Drill%20Chart.pdf (it also gives the major
//! diameters). Only threads that stand in both, with one drill, are here: 10-24 is #25 in the one and #22 in the other.
//! That M8 alone has the coarse pitch, which pitch that is, and that 6H is a nut and 6g a screw:
//! https://en.wikipedia.org/wiki/ISO_metric_screw_thread, read 2026-12-27.

use crate::file::Unit;
use crate::number::decimal_of;

/// Size, threads for an inch, major diameter and tap drill in inches.
const INCH: [(&str, &str, f64, &str); 20] = [
    ("0", "80", 0.060, ".0469"),
    ("2", "56", 0.086, ".0700"),
    ("2", "64", 0.086, ".0700"),
    ("4", "40", 0.112, ".0890"),
    ("4", "48", 0.112, ".0935"),
    ("6", "32", 0.138, ".1065"),
    ("6", "40", 0.138, ".1130"),
    ("8", "32", 0.164, ".1360"),
    ("8", "36", 0.164, ".1360"),
    ("10", "32", 0.190, ".1590"),
    ("12", "24", 0.216, ".1770"),
    ("12", "28", 0.216, ".1820"),
    ("1/4", "20", 0.250, ".2010"),
    ("1/4", "28", 0.250, ".2130"),
    ("5/16", "18", 0.3125, ".2570"),
    ("5/16", "24", 0.3125, ".2720"),
    ("3/8", "16", 0.375, ".3125"),
    ("3/8", "24", 0.375, ".3320"),
    ("1/2", "13", 0.500, ".4219"),
    ("1/2", "20", 0.500, ".4531"),
];
/// Nominal diameter, pitch, whether it is the coarse one, and tap drill, in mm.
const METRIC: [(f64, f64, bool, &str); 18] = [
    (1.6, 0.35, true, "1.25"),
    (2.0, 0.4, true, "1.60"),
    (2.5, 0.45, true, "2.05"),
    (3.0, 0.5, true, "2.50"),
    (4.0, 0.7, true, "3.30"),
    (5.0, 0.8, true, "4.20"),
    (6.0, 1.0, true, "5.00"),
    (6.0, 0.75, false, "5.25"),
    (7.0, 1.0, true, "6.00"),
    (7.0, 0.75, false, "6.25"),
    (8.0, 1.25, true, "6.80"),
    (8.0, 1.0, false, "7.00"),
    (10.0, 1.5, true, "8.50"),
    (10.0, 1.25, false, "8.80"),
    (12.0, 1.75, true, "10.30"),
    (12.0, 1.5, false, "10.50"),
    (14.0, 2.0, true, "12.10"),
    (14.0, 1.5, false, "12.50"),
];

/// A tapped hole.
#[derive(Clone, Debug, PartialEq)]
pub struct Tap {
    /// `#4-40`, `1/4-20`, `M6x1`
    pub name: String,
    /// The drilled size as text, its number and its unit.
    pub text: String,
    pub drill: f64,
    pub unit: Unit,
    /// In mm.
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

/// The digits, points and slashes at the start, and the rest.
fn number(text: &str) -> (&str, &str) {
    let own = |c: char| !(c.is_ascii_digit() || "./".contains(c));
    text.split_at(text.find(own).unwrap_or(text.len()))
}

/// The thread itself at the start of the text: its name, major diameter in mm, drill and unit; then what is left.
type Named<'a> = (String, Option<(f64, &'static str, Unit)>, &'a str);

fn named(text: &str) -> Option<Named<'_>> {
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
        return Some((name, row.map(|r| (r.0, r.3, Unit::Mm)), rest));
    }
    let bare = text.strip_prefix('#').unwrap_or(text);
    let (size, rest) = number(bare);
    let (threads, rest) = number(rest.trim_start().strip_prefix('-')?.trim_start());
    if size.is_empty() || threads.is_empty() {
        return None;
    }
    let row = INCH.iter().find(|(s, t, ..)| *s == size && *t == threads);
    let sign = if size.contains(['/', '.']) { "" } else { "#" };
    let known = row.map(|r| (r.2 * Unit::Inch.factor(), r.3, Unit::Inch));
    Some((format!("{sign}{size}-{threads}"), known, rest))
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
    let Some((name, known, rest)) = named(rest) else {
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
    let Some((major, table, table_unit)) = known else {
        return Thread::Open(NOT_LISTED, about(name));
    };
    let (text, its) = own.first().map_or((table, table_unit), |o| (*o, unit));
    let Some(drill) = decimal_of(text).filter(|d| *d >= crate::number::LEAST) else {
        return Thread::Open(WORD, about(text.into()));
    };
    Thread::Hole(Tap {
        name,
        text: text.into(),
        drill,
        unit: its,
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

    #[test]
    fn every_drill_is_a_number_between_the_core_and_the_outside() {
        for (size, threads, major, drill) in INCH {
            let (drill, threads) = (decimal_of(drill).unwrap(), decimal_of(threads).unwrap());
            assert!(
                drill < major && drill > major - 1.3 / threads,
                "{size}-{threads}"
            );
        }
        for (major, pitch, _, drill) in METRIC {
            let drill = decimal_of(drill).unwrap();
            assert!(
                drill < major && drill > major - 1.3 * pitch,
                "M{major}x{pitch}"
            );
        }
    }
}
