//! The numbers that a designer writes: the steps of each unit, and how often each is used.
//! Provenance: original code. The steps are those of decision 201 (whole and half mm; fractions down to 1/64, tenths and half
//! tenths of an inch) and the coarser ones above them. The weights are proposed, not measured: docs/decisions/143-measured.md.

use pdf2sc_sheet::Unit;

/// One comb of neat numbers: all multiples of `step`.
#[derive(Clone, Copy, Debug)]
pub struct Class {
    pub step: f64,
    /// How many of all sizes a designer takes from it.
    pub weight: f64,
    /// How plain a number of this comb is, from 0 to 1, whatever its error: 30 is plainer than 7.5. For the question whether
    /// the double or the half of all lengths is as good, where the likelihood cannot be fair: a coarser comb has fewer teeth.
    pub plain: f64,
}

/// A size that is on no comb: every sheet has some, such as a tap drill or a length that follows from others.
pub const NOT_NEAT: f64 = 0.03;
/// How plain a number is that is on no comb.
pub const NOT_PLAIN: f64 = 0.005;

/// No comb is used for a number of more than this many of its steps: nobody chooses 237.3 by tenths.
pub const MOST_STEPS: f64 = 400.0;

const fn class(step: f64, weight: f64, plain: f64) -> Class {
    Class {
        step,
        weight,
        plain,
    }
}

const MM: [Class; 7] = [
    class(100.0, 0.05, 1.0),
    class(50.0, 0.07, 1.0),
    class(10.0, 0.25, 1.0),
    class(5.0, 0.20, 0.8),
    class(1.0, 0.28, 0.5),
    class(0.5, 0.09, 0.1),
    class(0.1, 0.03, 0.02),
];

// A sheet in inches is written in fractions or in decimals, and each is tried: half of one and half of the other would
// make every sheet in inches look half as round as it is.
const FRACTION: [Class; 7] = [
    class(1.0, 0.18, 1.0),
    class(0.5, 0.16, 0.9),
    class(0.25, 0.20, 0.7),
    class(0.125, 0.20, 0.5),
    class(0.0625, 0.15, 0.3),
    class(0.03125, 0.06, 0.1),
    class(0.015625, 0.02, 0.03),
];

const DECIMAL: [Class; 7] = [
    class(1.0, 0.12, 1.0),
    class(0.5, 0.10, 0.9),
    class(0.25, 0.10, 0.7),
    class(0.125, 0.05, 0.3),
    class(0.1, 0.25, 0.6),
    class(0.05, 0.10, 0.3),
    class(0.01, 0.25, 0.15),
];

/// The way in which the numbers of a sheet are round.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grid {
    Mm,
    /// Inches in fractions down to 1/64.
    Fraction,
    /// Inches in tenths and hundredths.
    Decimal,
}

pub const GRIDS: [Grid; 3] = [Grid::Mm, Grid::Fraction, Grid::Decimal];

impl Grid {
    pub fn unit(self) -> Unit {
        match self {
            Self::Mm => Unit::Mm,
            Self::Fraction | Self::Decimal => Unit::Inch,
        }
    }

    pub fn classes(self) -> &'static [Class] {
        match self {
            Self::Mm => &MM,
            Self::Fraction => &FRACTION,
            Self::Decimal => &DECIMAL,
        }
    }

    /// How many mm of the part one of its unit is.
    pub fn mm(self) -> f64 {
        mm(self.unit())
    }

    /// No number is plainer than a whole mm, or than a sixteenth or a half tenth of an inch: ten times each length is
    /// plain too, and that says nothing.
    pub fn plain_cap(self) -> f64 {
        match self {
            Self::Mm => 0.5,
            Self::Fraction | Self::Decimal => 0.3,
        }
    }
}

/// How many mm one of this unit is.
pub fn mm(unit: Unit) -> f64 {
    match unit {
        Unit::Mm => 1.0,
        Unit::Inch => 25.4,
    }
}

/// The number as a person writes it: `12.5 mm`, `1 3/8 in`, `0.44 in`.
pub fn written(value: f64, unit: Unit) -> String {
    match unit {
        Unit::Mm => format!("{} mm", plain(value, 2)),
        Unit::Inch => {
            let parts = value * 64.0;
            let tenths = value * 20.0;
            let is_fraction = (parts - parts.round()).abs() < 1e-6;
            let is_decimal = (tenths - tenths.round()).abs() < 1e-6;
            if is_fraction && !is_decimal {
                format!("{} in", fraction(parts.round()))
            } else {
                format!("{} in", plain(value, 3))
            }
        }
    }
}

/// With at most `places` decimals, and no zeros at its end.
pub fn plain(value: f64, places: usize) -> String {
    let text = format!("{value:.places$}");
    if !text.contains('.') {
        return text;
    }
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn fraction(mut parts: f64) -> String {
    let mut below = 64.0;
    while below > 1.0 && (parts / 2.0).fract() == 0.0 {
        parts /= 2.0;
        below /= 2.0;
    }
    let whole = (parts / below).floor();
    let over = parts - whole * below;
    match (whole > 0.0, over > 0.0) {
        (true, true) => format!("{whole:.0} {over:.0}/{below:.0}"),
        (true, false) => format!("{whole:.0}"),
        _ => format!("{over:.0}/{below:.0}"),
    }
}
