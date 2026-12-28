//! One size that is written in two units: .313[7.95] or 2.00 (50.8).
//! Provenance: port of the brackets of `web/page/read-words.js`, of this repository.

use super::Unit;
use super::doubt::Doubt;
use super::letters::upper;
use super::scan::Scan;
use super::words::{Reading, size};

/// The text of a run, and the numbers in square brackets that stand in it.
pub fn brackets(text: &str) -> (String, Vec<String>) {
    let mut left = String::new();
    let mut inside = Vec::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('[') {
        let is_unit = |t: &str| ["", "MM", "IN", "IN.", "INCH", "\""].contains(&t);
        let found = after.split_once(']').filter(|(own, _)| {
            let own = upper(own);
            let mut s = Scan::new(own.trim());
            let size_before = before.contains(|c: char| c.is_ascii_digit());
            size_before && s.plain_number().is_some() && is_unit(s.rest().trim())
        });
        let Some((own, behind)) = found else { break };
        left.push_str(before.trim_end());
        inside.push(own.trim().to_string());
        rest = behind;
    }
    left.push_str(rest);
    (left, inside)
}

/// The same size in a second unit: .313[7.95]. Then the two numbers say the unit of the first one, also when it is not written.
pub fn second(read: &mut Reading, other: &str, unit: Option<Unit>) {
    let digits: String = other
        .chars()
        .filter(|c| c.is_ascii_digit() || matches!(c, '.' | ','))
        .collect();
    let n: f64 = digits.replace(',', ".").parse().unwrap_or(0.0);
    let near = |a: f64| (a - n).abs() <= 0.01 * n;
    let same = read.value.and_then(|v| {
        let inch = near(v * 25.4).then_some(Unit::Inch);
        inch.or(near(v / 25.4).then_some(Unit::Mm))
    });
    let Some(same) = same else {
        read.doubt(Doubt::NotTheSame(other.into()));
        return;
    };
    let own = *read.unit.get_or_insert(same);
    if unit.is_some_and(|u| u != own) {
        read.doubt(Doubt::OtherUnit(own));
    }
}

/// 2.00 (50.8): a second unit only when it is the same size. A whole number can be a count, 51 (2).
pub fn rounded(text: &str, unit: Option<Unit>) -> Option<Reading> {
    let (before, inside) = text.strip_suffix(')')?.rsplit_once('(')?;
    if inside.trim().chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let up = upper(inside);
    let mut s = Scan::new(up.trim());
    let n: f64 = s.plain_number()?.replace(',', ".").parse().ok()?;
    let _ = s.unit();
    let mut read = size(before.trim_end(), unit).filter(|r| s.at_end() && r.is_size())?;
    let by = n / read.value?;
    let same = [25.4, 1.0 / 25.4]
        .iter()
        .any(|k| (by / k - 1.0).abs() <= 0.01);
    second(&mut read, inside, unit);
    same.then_some(read)
}
