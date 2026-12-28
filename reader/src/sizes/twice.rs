//! One size that is written in two units: .313[7.95] or 2.00 (50.8).
//! Provenance: port of `second`, `rounded` and their patterns in `web/page/read-words.js`, of this repository.

use super::Unit;
use super::doubt::Doubt;
use super::measure::size;
use super::pattern::{Found, patterns};
use super::reading::Reading;
use super::run::Run;
use super::value::plain;

const OWN: &str = r#"(?:mm|inch|in\.?|")?"#;

patterns! {
    SQUARE = any_case(r"(?<=\d ?{OWN}) ?\[ ?[\d.,]+ ?{OWN} ?\]");
    /// Round brackets say many things: they hold a second unit only when it is the same size, 2.00 (50.8).
    ROUND = any_case(r"(?<=\d ?{OWN}) ?\( ?([\d.,]+) ?{OWN} ?\)$");
    MAY_COUNT = new(r"^ ?\( ?\d+ ?\)$");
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

/// Is it the same size? Then the two numbers say the unit of the first one, also when it is not written.
pub fn second(read: &mut Reading, inside: &[String], unit: Option<Unit>) {
    let told: Vec<&str> = inside.iter().map(|s| s.trim()).collect();
    let told = told.join(" ");
    let digits = |c: &char| c.is_ascii_digit() || matches!(c, '.' | ',');
    let n = plain(&told.chars().filter(digits).collect::<String>());
    let near = |a: f64| n.is_some_and(|n| (a - n).abs() <= 0.01 * n);
    let same = read.value.filter(|_| inside.len() == 1).and_then(|v| {
        let inch = near(v * 25.4).then_some(Unit::Inch);
        inch.or(near(v / 25.4).then_some(Unit::Mm))
    });
    let Some(same) = same else {
        read.word(told.clone());
        read.doubt(Doubt::NotTheSame(told));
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
