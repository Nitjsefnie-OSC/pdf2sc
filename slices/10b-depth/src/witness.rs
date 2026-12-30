//! The two witnesses of a depth, each by itself: what the words at a feature say, and what the other views show of it.
//! Provenance: original code. `DO NOT BREAK THRU` before THRU: rule 79 of docs/standards/RULES.md;
//! the rows of one note are one hole: rule 171; several depths all start at the top face: rule 183.

use crate::doubt::Doubt;
use crate::material::Piece;
use pdf2sc_features::{Feature, Role, Row, Sheet, inch_by_fraction, mm_of, rows};
use pdf2sc_sheet::{Holds, Sort, Unit};

/// What the words say, in mm.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Words {
    pub through: bool,
    /// It ends in the part, whatever else is said.
    pub blind: bool,
    pub deep: Option<f64>,
    /// The whole angle of a cone, in degrees.
    pub angle: Option<f64>,
    /// Two of them say different depths, or one says a depth and one THRU.
    pub differ: bool,
    /// What the unit of a depth leaves open; `open`: no depth may be taken from it.
    pub doubts: Vec<Doubt>,
    pub open: bool,
    /// What speaks against a hole that goes through.
    pub against: Option<Doubt>,
    /// The depth is a fraction on a sheet in mm, taken in inches: its number in mm, and the doubt, for a view that shows it so.
    pub fraction: Option<(f64, Doubt)>,
    /// The readings that said any of it.
    pub by: Vec<usize>,
}

impl Words {
    fn by_fraction(&mut self, reading: usize, mm: f64) {
        let doubt = Doubt::DepthByFraction { reading };
        self.doubts.push(doubt.clone());
        self.fraction = Some((mm, doubt));
    }
}

/// Hears what one reading says, by the rows of it that speak of this feature. `for_all`: it is a note for all holes.
fn hear<D>(sheet: &Sheet<D>, n: usize, rows: &[&Row], for_all: bool, out: &mut Words) {
    let Some(reading) = sheet.readings.get(n).map(|r| r.value()) else {
        return;
    };
    let whole = *sheet.settled.unit.value();
    let mut any = false;
    let goes = |out: &mut Words, deep: f64| {
        out.differ |= out.deep.is_some_and(|old| (old - deep).abs() > 0.01 * old);
        out.deep = out.deep.or(Some(deep));
    };
    let alone = reading
        .value
        .filter(|_| reading.sort == Sort::Depth && !for_all);
    for row in rows {
        any |= row.through || row.blind || row.deep.is_some() || row.angle.is_some();
        out.through |= row.through;
        out.blind |= row.blind;
        out.angle = out.angle.or(row.angle);
        let (Some(number), None) = (row.deep, alone) else {
            continue;
        };
        if row.deep_fraction && row.deep_unit.is_none() && whole == Unit::Mm {
            out.by_fraction(n, number);
            goes(out, number * mm_of(Unit::Inch));
            continue;
        }
        // A number with a sign goes by it. One without goes by the sheet, also where the note has the other unit.
        let other = reading.unit.is_some_and(|u| u != whole) && row.deep_unit.is_none();
        if other && reading.sort != Sort::Depth {
            out.doubts.push(match row.diameter_unit {
                Some(_) => Doubt::DepthUnitOpen { reading: n },
                None => Doubt::DepthUnit { reading: n },
            });
            out.open |= row.diameter_unit.is_some();
        }
        goes(out, number * mm_of(row.deep_unit.unwrap_or(whole)));
    }
    if let Some(value) = alone {
        any = true;
        if inch_by_fraction(reading, whole) {
            out.by_fraction(n, value);
            goes(out, value * mm_of(Unit::Inch));
        } else {
            goes(out, value * mm_of(reading.unit.unwrap_or(whole)));
        }
    }
    if any {
        out.by.push(n);
    }
}

/// The number of a note in a list is none of its sizes: `2. ALL HOLES THRU`.
fn without_item(text: &str) -> &str {
    let rest = text.trim_start();
    let behind = rest.trim_start_matches(|c: char| c.is_ascii_digit());
    match behind.strip_prefix(['.', ')']).map(str::trim_start) {
        Some(words) if behind.len() < rest.len() && words.to_uppercase().starts_with("ALL ") => {
            words
        }
        _ => text,
    }
}

/// Does a note for all holes say more than that they go through or how deep they are? Then it may not mean each of them: ALL HOLES
/// THRU EXCEPT Ø8, ALL .281 HOLES THRU, or a count that is not `holes`, how many there are (docs/decisions/201-always-a-file.md;
/// `plugin/src/build/all_through.rs` keeps the mark at each hole too).
fn says_more(rows: &[Row], holes: usize) -> bool {
    let more = |r: &Row| {
        let sized = r.diameter.is_some() || r.bare || r.thread.is_some() || r.mouth.is_some();
        let some = r.count.is_some_and(|n| n != holes as f64);
        sized || some || r.unknown || r.far_side || r.circle
    };
    rows.iter().any(more)
}

/// What speaks against a hole that goes through because nothing says how deep it is: a view that shows hidden lines and none of
/// it, or a text that speaks of a depth and stands at no feature (docs/decisions/201-always-a-file.md).
fn against<D>(sheet: &Sheet<D>, all: &[&Feature], feature: &Feature) -> Option<Doubt> {
    if let Some(&view) = feature.unseen.first() {
        return Some(Doubt::NotInView { view });
    }
    let speaks = |r: &Row| r.deep.is_some() || r.blind || r.mouth.is_some();
    let loose = sheet.readings.iter().enumerate().find(|(n, r)| {
        !all.iter().any(|f| f.said.contains(n))
            && (r.value().sort == Sort::Depth || rows(&r.value().text).iter().any(speaks))
    });
    loose.map(|(reading, _)| Doubt::DepthElsewhere { reading })
}

pub(crate) fn words<D>(sheet: &Sheet<D>, all: &[&Feature], feature: &Feature) -> Words {
    let mut out = Words::default();
    let is_mouth = matches!(feature.role, Role::Mouth { .. });
    for &n in &feature.said {
        let Some(reading) = sheet.readings.get(n) else {
            continue;
        };
        // A note with a row for a mouth speaks to each round of its own; one without speaks to the round at which it stands.
        let split = rows(&reading.value().text)
            .iter()
            .any(|r| r.mouth.is_some());
        let own = |r: &&(Row, usize)| r.1 == n && (!split || r.0.mouth.is_some() == is_mouth);
        let its: Vec<&Row> = feature.rows.iter().filter(own).map(|r| &r.0).collect();
        hear(sheet, n, &its, false, &mut out);
    }
    // A note for all holes speaks to a hole that has no word of its own.
    let silent = !out.through && !out.blind && out.deep.is_none();
    let is_hole = |f: &Feature| matches!(f.role, Role::Hole | Role::Tapped(_));
    if silent && is_hole(feature) {
        let holes = all.iter().filter(|f| is_hole(f)).count();
        for tie in sheet.ties.iter().filter(|t| t.value().span.is_none()) {
            let n = tie.value().reading;
            let Some(reading) = sheet.readings.get(n).map(|r| r.value()) else {
                continue;
            };
            let Holds::Each { marked, .. } = &reading.holds else {
                continue;
            };
            let said = rows(without_item(&reading.text));
            let own: Vec<&Row> = said.iter().filter(|r| r.mouth.is_none()).collect();
            hear(sheet, n, &own, true, &mut out);
            if marked.is_some() || says_more(&said, holes) {
                out.doubts.push(Doubt::NotForAll { reading: n });
            }
        }
    }
    out.differ |= out.through && !out.blind && out.deep.is_some();
    out.against = against(sheet, all, feature);
    out
}

/// What a view shows: it goes from face to face, or it begins at one face and ends in the part.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Shown {
    Through,
    /// `high`: it begins at the high face. `numbered`: a number says where it ends.
    Blind {
        high: bool,
        deep: f64,
        numbered: bool,
    },
    BeginsNowhere,
}

/// `far`: from where to where the walls go, with what is known of each end; `piece`: the material there; `near`: what two
/// places of one line may differ, in mm.
pub(crate) fn shown(far: [f64; 2], numbered: [bool; 2], piece: Piece, near: f64) -> Shown {
    let low = (far[0] - piece[0]).abs() <= near || far[0] < piece[0];
    let high = (far[1] - piece[1]).abs() <= near || far[1] > piece[1];
    match (low, high) {
        (true, true) => Shown::Through,
        (true, false) => Shown::Blind {
            high: false,
            deep: far[1] - piece[0],
            numbered: numbered[1],
        },
        (false, true) => Shown::Blind {
            high: true,
            deep: piece[1] - far[0],
            numbered: numbered[0],
        },
        (false, false) => Shown::BeginsNowhere,
    }
}
