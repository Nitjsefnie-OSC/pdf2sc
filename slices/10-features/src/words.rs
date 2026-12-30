//! What the note at a hole says beyond its one value: THRU, a depth, a counterbore, a countersink, a spotface, a thread with its
//! pitch, its depth and its drill, the far side, left-hand, a bolt circle. `sheet::Reading` has one value and no place for these,
//! so they are read from its text (`note.rs`); they belong to slice 4 when the seam has fields for them.
//! Provenance: original code. The forms of the notes are those of docs/standards/RULES.md: rules 62,
//! 72, 73, 79, 171, 174 and 183, and HARM.md 8, 10, 12 and 13.

use crate::tokens::{Figure, Token, figure, is_fraction, number, word};
use pdf2sc_sheet::{Reading, Unit};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mouth {
    Counterbore,
    Countersink,
    Spotface,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Thread {
    /// As it is written: `M8`, `.190-32 UNF`.
    pub name: String,
    /// In mm for a metric thread and in inches for one of the inch series, whatever the sheet is in (rule 48).
    pub nominal: Option<f64>,
    pub pitch: Option<f64>,
    /// How deep the full thread goes, in the unit of the note.
    pub deep: Option<f64>,
    pub left_hand: bool,
}

/// One row of a note: the hole, or one of its mouths. All numbers are as they are written, in the unit of the note, but where a
/// number has a sign of its own (`6 MM DEEP`, `.25" DEEP`): docs/decisions/301-unit-kinds.md.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    pub mouth: Option<Mouth>,
    pub diameter: Option<f64>,
    pub diameter_unit: Option<Unit>,
    /// A number stood alone, without the sign for diameter: `.25 DRILL`. It can be the size of the hole, or that of the mouth whose
    /// name is behind it. Its value is that of the reading.
    pub bare: bool,
    /// How often, as the row says it: `4X`, `ALL 8 HOLES`. In mm the 8 can be a size too.
    pub count: Option<f64>,
    /// It is written as a fraction: nobody writes a fraction of a mm. The same for the depth.
    pub diameter_fraction: bool,
    pub deep: Option<f64>,
    pub deep_unit: Option<Unit>,
    pub deep_fraction: bool,
    pub through: bool,
    /// DO NOT BREAK THRU, NOT THRU, BLIND, or a word for a depth whose number is not there: it ends in the part, whatever else
    /// the row says.
    pub blind: bool,
    /// The whole angle of a countersink, in degrees.
    pub angle: Option<f64>,
    pub thread: Option<Thread>,
    pub far_side: bool,
    /// The round is a circle on which holes stand, and no hole.
    pub circle: bool,
    /// A word, a sign or a number of it is not known, or it says one thing twice.
    pub unknown: bool,
}

pub fn mm_of(unit: Unit) -> f64 {
    match unit {
        Unit::Mm => 1.0,
        Unit::Inch => 25.4,
    }
}

/// Is the value of this reading a fraction without a sign on a sheet in mm? Then it is in inches, with a mark, unless its line
/// fits in mm (docs/decisions/301-unit-kinds.md).
pub fn inch_by_fraction(reading: &Reading, sheet: Unit) -> bool {
    sheet == Unit::Mm && reading.unit.is_none() && is_fraction(&reading.text)
}

impl Row {
    /// It says nothing yet, or only how often.
    pub(crate) fn is_empty(&self) -> bool {
        let same = Self {
            count: self.count,
            ..Self::default()
        };
        *self == same
    }

    /// It says how large, and nothing else but how often.
    pub(crate) fn is_only_a_size(&self) -> bool {
        let same = Self {
            bare: self.bare,
            diameter: self.diameter,
            diameter_unit: self.diameter_unit,
            diameter_fraction: self.diameter_fraction,
            count: self.count,
            ..Self::default()
        };
        !self.is_empty() && *self == same
    }

    /// Its diameter is a fraction without a sign, and `unit`, that of the note, is mm.
    pub(crate) fn is_inch_by_fraction(&self, unit: f64) -> bool {
        self.diameter_fraction && self.diameter_unit.is_none() && unit == mm_of(Unit::Mm)
    }

    /// The diameter in mm; `unit`: that of the note, for a number without a sign of its own.
    pub(crate) fn wide(&self, unit: f64) -> Option<f64> {
        let unit = if self.is_inch_by_fraction(unit) {
            mm_of(Unit::Inch)
        } else {
            self.diameter_unit.map_or(unit, mm_of)
        };
        self.diameter.map(|d| d * unit)
    }

    /// Two depths in one row both start at the top face, and the deepest is the whole depth (rule 183). It says so.
    pub(crate) fn goes(&mut self, said: Figure) {
        let mm = |d: f64, unit: Option<Unit>| d * unit.map_or(1.0, mm_of);
        let old = self.deep.map(|d| mm(d, self.deep_unit));
        self.unknown |= said.unclear || old.is_some_and(|d| d != mm(said.value, said.unit));
        if self.deep.is_none_or(|d| d < said.value) {
            (self.deep, self.deep_unit) = (Some(said.value), said.unit);
            self.deep_fraction = said.fraction;
        }
    }

    /// Two different diameters in one row: one of them is that of something else.
    pub(crate) fn across(&mut self, said: Figure) {
        self.unknown |= said.unclear || self.diameter.is_some_and(|d| d != said.value);
        (self.diameter, self.diameter_unit) = (Some(said.value), said.unit);
        self.diameter_fraction = said.fraction;
    }
}

/// `M8`, `M10X1.5`: the letter M with its number, and what stands behind its cross.
pub(crate) fn metric(all: &[Token], i: usize, row: &mut Row) -> Option<usize> {
    if word(all, i) != Some("M") {
        return None;
    }
    let nominal = number(all, i + 1)?;
    let mut thread = Thread {
        name: format!("M{nominal}"),
        nominal: Some(nominal),
        ..Thread::default()
    };
    let mut at = i + 2;
    let cross =
        |at: usize| matches!(all.get(at), Some(Token::Sign('×'))) || word(all, at) == Some("X");
    if cross(at)
        && let Some(behind) = number(all, at + 1)
    {
        at += 2;
        let stroke = matches!(all.get(at), Some(Token::Sign('/')));
        // Rule 72: small is the pitch. Rule 73: before a stroke it is the depth of the thread, and behind it the drill.
        if stroke {
            thread.deep = Some(behind);
            at += 1;
            if matches!(all.get(at), Some(Token::Sign('Ø'))) {
                row.diameter = number(all, at + 1);
                at += 2;
                if cross(at) {
                    row.deep = number(all, at + 1);
                    at += 2;
                }
            } else {
                row.deep = number(all, at);
                at += 1;
            }
        } else if behind < nominal / 4.0 {
            thread.pitch = Some(behind);
        } else if behind >= nominal {
            thread.deep = Some(behind);
        } else {
            row.unknown = true;
        }
    }
    row.unknown |= row.thread.is_some();
    row.thread = Some(thread);
    Some(at)
}

const SERIES: [&str; 6] = ["UNC", "UNF", "UNEF", "UNS", "UN", "NPT"];

pub(crate) fn is_series(word: &str) -> bool {
    SERIES.contains(&word)
}

/// `1/4-20 UNC`, `10-32 UNF`: `size` is the number that begins it. Gives the thread and what stands behind it.
pub(crate) fn inch_thread(all: &[Token], size: &Figure) -> Option<(Thread, usize)> {
    let dash = matches!(all.get(size.next), Some(Token::Sign('-') | Token::Hyphen));
    let threads = figure(all, size.next + 1)?;
    let series = word(all, threads.next).filter(|w| dash && is_series(w))?;
    // A whole number is the number of a small screw, 0.060 in and 0.013 in more for each, or it is whole inches. The numbered ones
    // have 24 threads for an inch and more, and 1 inch has 8: the table of plugin/src/build/thread_table.rs, with its sources.
    let whole = !size.fraction && size.unit.is_none() && size.value.fract() == 0.0;
    let outside = if whole && threads.value >= 24.0 {
        0.060 + 0.013 * size.value
    } else {
        size.value
    };
    let thread = Thread {
        name: format!("{}-{} {series}", size.value, threads.value),
        nominal: Some(outside),
        ..Thread::default()
    };
    Some((thread, threads.next + 1))
}
