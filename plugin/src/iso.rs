//! The limits for lengths behind the two standards that a drawing can name, in mm, both ways the same.
//! Provenance: ISO 2768-1:1989, table 1, page 2, in its Indian edition IS 2102 (Part 1):1993, and ISO 13920:2023,
//! table 1, page 2, in the publisher's preview; the numbers of web/page/iso-tolerances.js, and the sources and what is
//! left out are in docs/decisions/56-general-tolerance.md. Only the numbers that are needed.

use crate::file::{Kind, Tolerance, Unit};

/// Up to and with so many mm; what has no value there is None.
struct Table {
    /// A size below it has none.
    least: f64,
    /// Nor has one up to and with this.
    above: f64,
    to: &'static [f64],
    classes: &'static [(&'static str, &'static [Option<f64>])],
}

const fn all<const N: usize>(n: [f64; N]) -> [Option<f64>; N] {
    let mut out = [None; N];
    let mut i = 0;
    while i < N {
        // 0 stands for no value.
        if n[i] > 0.0 {
            out[i] = Some(n[i]);
        }
        i += 1;
    }
    out
}

const MACHINED: Table = Table {
    least: 0.5,
    above: 0.0,
    to: &[3.0, 6.0, 30.0, 120.0, 400.0, 1000.0, 2000.0, 4000.0],
    classes: &[
        ("f", &all([0.05, 0.05, 0.1, 0.15, 0.2, 0.3, 0.5, 0.0])),
        ("m", &all([0.1, 0.1, 0.2, 0.3, 0.5, 0.8, 1.2, 2.0])),
        ("c", &all([0.2, 0.3, 0.5, 0.8, 1.2, 2.0, 3.0, 4.0])),
        ("v", &all([0.0, 0.5, 1.0, 1.5, 2.5, 4.0, 6.0, 8.0])),
    ],
};

const WELDED: Table = Table {
    least: 0.0,
    above: 2.0,
    to: &[
        30.0,
        120.0,
        400.0,
        1000.0,
        2000.0,
        4000.0,
        8000.0,
        12000.0,
        16000.0,
        20000.0,
        f64::INFINITY,
    ],
    classes: &[
        (
            "A",
            &all([1.0, 1.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0]),
        ),
        (
            "B",
            &all([1.0, 2.0, 2.0, 3.0, 4.0, 6.0, 8.0, 10.0, 12.0, 14.0, 16.0]),
        ),
        (
            "C",
            &all([1.0, 3.0, 4.0, 6.0, 8.0, 11.0, 14.0, 18.0, 21.0, 24.0, 27.0]),
        ),
        (
            "D",
            &all([1.0, 4.0, 7.0, 9.0, 12.0, 16.0, 21.0, 27.0, 32.0, 36.0, 40.0]),
        ),
    ],
};

/// `ISO 2768-mK`: its number, and the letter of its class: `m`, or `mK` with the one for form. `constructor` is no class c.
fn parts(standard: &str) -> Option<(&str, &str)> {
    let rest = standard.strip_prefix("ISO ")?;
    let digits = rest.find(|c: char| !c.is_ascii_digit());
    let (number, behind) = rest.split_at(digits.unwrap_or(rest.len()));
    let class = behind.strip_prefix('-').unwrap_or("");
    // The second letter is the class for form, of each standard its own.
    let forms = if number == "2768" { "HKL" } else { "EFGH" };
    let letters = class.len() <= 2
        && class
            .chars()
            .skip(1)
            .all(|c| forms.contains(c.to_ascii_uppercase()));
    Some((number, class.get(..1).filter(|_| letters).unwrap_or("")))
}

/// The tolerance of a size by a standard such as ISO 2768-m, or why there is none here.
pub fn by_standard(
    standard: &str,
    kind: Kind,
    value: f64,
    unit: Unit,
) -> Result<Tolerance, String> {
    let (number, class) = parts(standard).unwrap_or_default();
    let table = match number {
        "2768" => MACHINED,
        "13920" => WELDED,
        _ => {
            return Err(format!(
                "this plugin does not know the values of {standard}"
            ));
        }
    };
    let Some((_, limits)) = table.classes.iter().find(|(c, _)| *c == class) else {
        return Err(match standard.contains('-') {
            true if class.is_empty() => format!("{standard} has no class that is known"),
            _ => format!("the drawing names {standard} without its class"),
        });
    };
    if kind == Kind::Angle {
        return Err(format!(
            "{standard} gives it by the length of the shorter side: look it up there"
        ));
    }
    if kind == Kind::Radius && number == "2768" {
        return Err(format!(
            "{standard} has a table of its own for radii: look it up there"
        ));
    }
    if unit != Unit::Mm {
        return Err(format!("{standard} has its values in millimeters"));
    }
    let row = table.to.iter().position(|to| value <= *to);
    let limit = row.and_then(|i| limits[i]);
    match limit.filter(|_| value >= table.least && value > table.above) {
        Some(n) => Ok(Tolerance {
            upper: n,
            lower: -n,
        }),
        None => Err(format!("{standard} has no value for this size")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_that_begins_with_the_letter_of_a_class_is_no_class() {
        let of = |standard: &str| by_standard(standard, Kind::Length, 100.0, Unit::Mm);
        for (standard, upper) in [
            ("ISO 2768-c", 0.8),
            ("ISO 2768-mK", 0.3),
            ("ISO 13920-BE", 2.0),
        ] {
            assert_eq!(of(standard).map(|t| t.upper), Ok(upper), "{standard}");
        }
        for standard in [
            "ISO 2768-constructor",
            "ISO 2768-medium",
            "ISO 13920-Better",
            "ISO 2768-m1",
            "ISO 2768-cx",
        ] {
            assert!(of(standard).is_err(), "{standard}: {:?}", of(standard));
        }
    }
}
