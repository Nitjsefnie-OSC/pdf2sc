//! One size that is written in two units: .313[7.95] or 2.00 (50.8).
//! Provenance: port of `second`, `rounded` and their patterns in `web/page/read-twice.js`, of this repository.

use super::Unit;
use super::convert::{Two, Written};
use super::doubt::Doubt;
use super::measure::{size, unit_of};
use super::pattern::{Found, patterns};
use super::reading::Reading;
use super::run::Run;
use super::second::is_same_tolerance;
use super::value::plain;

const OWN: &str = r#"(?:mm|inch|in\.?|")?"#;

patterns! {
    SQUARE = any_case(r"(?<=\d ?{OWN}) ?\[ ?[\d.,]+ ?{OWN} ?\]");
    /// Round brackets say many things: they hold a second unit only when it is the same size, 2.00 (50.8).
    ROUND = any_case(r"(?<=\d ?{OWN}) ?\( ?([\d.,]+) ?{OWN} ?\)$");
    MAY_COUNT = new(r"^ ?\( ?\d+ ?\)$");
    /// The first number with its unit, and the one in brackets. Not with a tolerance: nobody knows which unit that has.
    TWICE = any_case(r#"(?<![\d.,/⁄'±+-] ?)(\d+[.,]\d+|[.,]\d+|\d+) ?(mm|inch|in\.?|") ?([\[(]) ?(\d+[.,]\d+|[.,]\d+|\d+) ?(mm|inch|in\.?|")? ?([\])])(?!.*[±+]|.*- ?[\d.,])"#);
}

/// The unit at a number wins over the one of the sheet (#125): of 0.63in [15.9mm] on a sheet in millimeters 15.9 is the size,
/// and the other one is told beside it.
pub fn in_unit(text: &str, unit: Option<Unit>) -> String {
    let Some(unit) = unit else {
        return text.to_string();
    };
    TWICE.replaced(text, |f| {
        let part = |i| f.group(i).unwrap_or_default();
        let (first, own, open, other, its, close) =
            (part(1), part(2), part(3), part(4), part(5), part(6));
        let is_other = match unit_of(&its) {
            Some(its) => its == unit,
            None => !may_count(&format!("{open}{other}{close}")),
        };
        if unit_of(&own) == Some(unit) || !is_other {
            return f.all();
        }
        let set = match unit {
            Unit::Mm => "mm",
            Unit::Inch => "in",
        };
        format!("{other} {set} {open}{first}{own}{close}")
    })
}

/// A whole number without a unit can be a count, 51 (2).
pub fn may_count(text: &str) -> bool {
    MAY_COUNT.is(text)
}

/// The text of a run without the numbers in square brackets that stand in it, and these.
pub fn square(text: &str) -> (String, Vec<String>) {
    let inside: Vec<String> = SQUARE.all(text).iter().map(Found::all).collect();
    (SQUARE.without(text), inside)
}

/// Is it the same size, converted to the last digit that it shows? Then the two numbers say the unit of the first one, also when
/// it is not written.
pub fn second(read: &mut Reading, inside: &[String], unit: Option<Unit>) {
    let told: Vec<&str> = inside.iter().map(|s| s.trim()).collect();
    let told = told.join(" ");
    let is_one = inside.len() == 1 && read.value.is_some();
    let both = Written::of(&read.text).filter(|_| is_one);
    let both = both.zip(Written::of(&told));
    let ways = [Unit::Inch, Unit::Mm].map(|own| (own, both.map(|(a, b)| Two::new(a, own, b))));
    let same = ways.iter().find(|(own, two)| {
        read.unit.is_none_or(|unit| unit == *own) && two.is_some_and(|two| two.agrees(*own))
    });
    let Some((same, _)) = same.copied() else {
        let two = ways.iter().filter_map(|(_, two)| *two);
        let apart = two.map(|two| two.apart()).min_by(f64::total_cmp);
        let near = ways.iter().any(|(_, two)| two.is_some_and(|t| t.is_near()));
        read.word(told.clone());
        read.doubt(Doubt::NotTheSame {
            own: read.text.clone(),
            other: told,
            apart: apart.filter(|_| near),
        });
        return;
    };
    read.told.push(format!(
        "Beside it stands the same size in another unit: {told}."
    ));
    let own = *read.unit.get_or_insert(same);
    if unit.is_some_and(|u| u != own) {
        read.doubt(Doubt::OtherUnit(own));
    }
}

/// The same for the number that `dual.rs` took out of the text. Its limits are compared, and never taken: they were converted too.
pub fn beside(read: &mut Reading, r: &Run, other: &str, unit: Option<Unit>) {
    second(read, &[other.to_string()], unit);
    let own = Run::plain(other.trim_matches(['[', ']', '(', ')', ' ']));
    let limits = size(&own, &own.text, None).and_then(|o| o.tolerance);
    let (mine, its) = ((read.tolerance, r), (limits, &own));
    let is_same = match unit.or(read.unit) {
        Some(Unit::Inch) => is_same_tolerance(its, mine),
        _ => is_same_tolerance(mine, its),
    };
    if !is_same || (limits.is_some() && read.tolerance.is_none()) {
        read.doubt(Doubt::OtherSays(other.into()));
    }
}

pub fn rounded(r: &Run, text: &str, unit: Option<Unit>) -> Option<Reading> {
    let found = ROUND.find(text).filter(|f| !may_count(&f.all()))?;
    let mut read = size(r, &found.before(), unit)?;
    let by = plain(&found.group(1)?)? / read.value?;
    let same = |n: f64| (by / n - 1.0).abs() <= 0.01;
    (same(25.4) || same(1.0 / 25.4)).then(|| {
        second(&mut read, &[found.all()], unit);
        read
    })
}
