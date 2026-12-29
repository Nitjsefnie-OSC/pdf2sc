//! The number for a length that was measured from the lines (#201): a neat one, when just one lies within the error of the
//! measuring, and else no more places than the lines can tell.
//! Provenance: original code; school arithmetic. The rules are docs/decisions/201-assumed.md.

use crate::file::Unit;

/// A step between neat numbers has to be so many times the error, or almost every length would be near one of them.
const CLEAR: f64 = 4.0;
/// The steps of neat numbers, the coarsest one first. In inches a fraction and a decimal can both be meant.
const MM: [&[f64]; 1] = [&[1.0, 0.5]];
const INCH: [&[f64]; 2] = [
    &[1.0, 0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625],
    &[1.0, 0.1, 0.05],
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Number {
    pub value: f64,
    pub neat: bool,
}

/// The first of these steps that has a number within the error.
fn near(value: f64, off: f64, steps: &[f64]) -> Option<f64> {
    let clear = steps.iter().filter(|step| **step >= CLEAR * off);
    // 1/64 has six decimal places, and no number has more.
    let whole = |n: f64| (n * 1e6).round() / 1e6;
    let mut found = clear.map(|step| whole((value / step).round() * step));
    found.find(|n| *n > 0.0 && (n - value).abs() <= off)
}

/// `value` and by how much it can be off, both in `unit`.
pub fn number(value: f64, off: f64, unit: Unit) -> Number {
    let kinds: &[&[f64]] = if unit == Unit::Inch { &INCH } else { &MM };
    let mut found: Vec<f64> = kinds.iter().filter_map(|s| near(value, off, s)).collect();
    found.dedup();
    if let [value] = found[..] {
        return Number { value, neat: true };
    }
    let digits = places(off);
    let by = 10f64.powi(digits as i32);
    Number {
        value: (value * by).round() / by,
        neat: false,
    }
}

/// How many decimal places a length has that can be off by so much: rounding must not add more than that.
pub fn places(off: f64) -> usize {
    (0..6)
        .find(|n| 0.5 * 0.1f64.powi(*n) <= off)
        .unwrap_or(6)
        .try_into()
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn neat(value: f64, off: f64, unit: Unit) -> Option<f64> {
        let n = number(value, off, unit);
        n.neat.then_some(n.value)
    }

    #[test]
    fn a_neat_number_within_the_error_is_taken() {
        assert_eq!(neat(14.97, 0.06, Unit::Mm), Some(15.0));
        assert_eq!(neat(14.46, 0.06, Unit::Mm), Some(14.5));
        assert_eq!(neat(0.8731, 0.003, Unit::Inch), Some(0.875));
        assert_eq!(neat(0.301, 0.003, Unit::Inch), Some(0.3));
        assert_eq!(neat(0.2515, 0.003, Unit::Inch), Some(0.25));
    }

    #[test]
    fn else_it_has_the_places_that_the_lines_can_tell() {
        let of = |value, off| number(value, off, Unit::Mm);
        let plain = |value| Number { value, neat: false };
        assert_eq!(of(14.8234, 0.06), plain(14.8));
        assert_eq!(of(14.8234, 0.006), plain(14.82));
        // Half a mm is no clear step when each length can be off by 0.2 mm.
        assert_eq!(of(14.4, 0.2), plain(14.4));
        assert_eq!(neat(14.9, 0.2, Unit::Mm), Some(15.0));
    }

    #[test]
    fn of_two_neat_numbers_that_are_both_possible_none_is_taken() {
        // 19/64 is 0.2969, and 0.3 is as near.
        assert_eq!(neat(0.2985, 0.0035, Unit::Inch), None);
        assert_eq!(number(0.2985, 0.0035, Unit::Inch).value, 0.299);
    }
}
